# Spec Delta

## ADDED Requirements

### Requirement: An IPv6 address is asked over IPv6
When the address of a search, or the stored address of a configured Apple TV, is an IPv6 address
that is not link-local, the driver SHALL ask that host over IPv6 (an IPv4-mapped address counts
as IPv4). An error of that query SHALL NOT end the search: the multicast scan SHALL follow. A
link-local IPv6 address has no scope id, so the query may not reach the host, and the multicast
scan SHALL follow when there is no answer.

#### Scenario: An IPv6 address in a network that blocks multicast
- **WHEN** the user enters a global IPv6 address of an Apple TV, and mDNS multicast is blocked
- **THEN** the search lists the Apple TV

#### Scenario: A computer without IPv6
- **WHEN** the user enters an IPv6 address and the computer of the driver has no IPv6 route
- **THEN** the driver logs `no answer from <address>, scanning the network` and runs the
  multicast scan

#### Scenario: A link-local IPv6 address
- **WHEN** the user enters a link-local IPv6 address
- **THEN** the driver logs `no answer from <address>, scanning the network` and runs the
  multicast scan
