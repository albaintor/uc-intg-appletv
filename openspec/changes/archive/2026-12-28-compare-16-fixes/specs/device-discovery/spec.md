# Spec Delta

## MODIFIED Requirements

### Requirement: Each found Apple TV gets one address to store
For each found Apple TV the driver SHALL pick the address to store: the entered address if it is
an address of that Apple TV and not a link-local IPv6 address, else its first IPv4 address, else
its first IPv6 address that is not link-local. An Apple TV with only link-local IPv6 addresses
SHALL have no stored address. The choice page SHALL show each Apple TV as `<name> (<address>)`,
or only the name without an address.

#### Scenario: An Apple TV with IPv4 and IPv6
- **WHEN** a found Apple TV named Living Room has the addresses `fe80::1` and `192.0.2.10`
- **THEN** the choice page shows `Living Room (192.0.2.10)`

#### Scenario: An entered IPv6 address
- **WHEN** the user enters `2001:db8::2` and the found Apple TV named Living Room has the addresses `192.0.2.10` and `2001:db8::2`
- **THEN** the stored address of the Apple TV is `2001:db8::2`

#### Scenario: An entered link-local IPv6 address
- **WHEN** the user enters `fe80::1` and the found Apple TV has the addresses `fe80::1` and `192.0.2.10`
- **THEN** the stored address of the Apple TV is `192.0.2.10`
