# Spec Delta

## ADDED Requirements

### Requirement: The wake is sent again while the Apple TV stays asleep
When a command wakes an Apple TV that reports that it is asleep, and the Apple TV still reports
asleep 10 s later, the wake SHALL be sent again, every 10 s and at most 3 more times. The answer
to the Remote SHALL NOT wait for these wakes. They SHALL stop when the Apple TV reports another
power state, at `off`, at the next wake, when one of them fails and when the connection closes.

#### Scenario: The Apple TV ignores the first wake
- **GIVEN** the Apple TV went to sleep right after it woke
- **WHEN** a Remote sends `on` and the Apple TV ignores the wake
- **THEN** the Remote gets the answer as for a wake that works
- **AND** the media player leaves the state `OFF` after a later wake, with no second `on`

#### Scenario: Off after on
- **WHEN** a Remote sends `on` and then `off` while the Apple TV still reports asleep
- **THEN** no other wake is sent
