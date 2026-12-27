# Proposal

## Why

A user who enters the IP address of an Apple TV often has a network that blocks mDNS multicast.
With an IPv6 address the driver cannot ask that host today: it sends the direct query from an
IPv4 socket, the send fails, and only the multicast scan is left. So an entered IPv6 address
finds the Apple TV only in a network where the address was not needed. The same holds for a
stored IPv6 address when the driver looks for a configured Apple TV.

## What Changes

- The direct query to an IPv6 address is sent from an IPv6 socket, in the setup search and in
  the search for a configured Apple TV.
- An error of a direct query to an IPv6 address never ends the search: the multicast scan
  follows, as today.
- A link-local IPv6 address still gets no direct query that can reach it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `device-discovery`: ADDED "An IPv6 address is asked over IPv6".

## Impact

- Integration API messages: none.
- Apple TV protocol messages: the mDNS query that exists, sent over IPv6.
- tvOS versions: none known. Not tested on a device yet (tasks.md, phase 3).
- No work in `ucr-integration` or `ratv`: `ratv::discovery::ScanOptions::bind` exists. No new
  dependency.
- Code: `src/device/discovery.rs`. Docs: `docs/ARCHITECTURE.md`, `CHANGELOG.md`.
- Which address is stored does not change: an Apple TV with an IPv4 address stores it.
