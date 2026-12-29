# Spec Delta

## MODIFIED Requirements

### Requirement: The library releases a hold that the Remote no longer sends
The library SHALL release a hold about 500 ms after the last repeat of the held button from the
Remote. It SHALL also release it when the Remote goes away, when another command comes for an
entity of the same device, when the entity is removed and when the driver stops. The driver SHALL
handle each of these releases as the release of the button.

#### Scenario: The release of the Remote is lost
- **WHEN** a key is held and no repeat and no `stop_send` comes from the Remote for 500 ms
- **THEN** the library releases the hold, and the driver sends the key up
