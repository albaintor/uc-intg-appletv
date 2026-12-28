# Spec Delta

## MODIFIED Requirements

### Requirement: The advanced setup can enter an address or restore a backup
With the advanced setup, a first setup, a reset and an add SHALL first show a page with the
choice to search the network or to enter an address, and, except for an add, to restore a
backup. An address typed on the address page SHALL become the entered address only of the found
Apple TV that has it and stores it (see `device-discovery`).

#### Scenario: An IPv6 address of an Apple TV that also has IPv4
- **WHEN** the user enters an IPv6 address, which is not link-local, of an Apple TV that also has an IPv4 address
- **THEN** the device stores the IPv6 address as its entered address

#### Scenario: A link-local IPv6 address of an Apple TV that also has IPv4
- **WHEN** the user enters a link-local IPv6 address of an Apple TV that also has an IPv4 address
- **THEN** the device stores the IPv4 address and has no entered address
