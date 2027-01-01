# Spec Delta

## MODIFIED Requirements

### Requirement: The AirPlay scan runs only when the list is old
At a connect and every 5 minutes, the driver SHALL scan the network for AirPlay devices that can
join the audio group, only while MRP is open, no scan runs and the last scan that found all known
devices is 4.5 minutes old or older. The scan SHALL take 5 s and leave out the Apple TV itself. A
failed scan SHALL be logged as `[<name>] AirPlay scan failed: <error>`.

#### Scenario: Two connects in a minute
- **GIVEN** the AirPlay scan of a connect has found all known devices
- **WHEN** the device connects again within one minute
- **THEN** no new AirPlay scan runs

## ADDED Requirements

### Requirement: A speaker that misses a scan stays in the list
A known AirPlay device that does not answer a scan SHALL stay in the audio output list until it
misses 3 scans in a row. A failed scan SHALL NOT count as a miss. While a known device misses, the
next scan SHALL come 15 s after the last one, also after a failed scan, or at the next connect.

#### Scenario: One lost answer
- **GIVEN** the speaker `Kitchen` is in the audio output list
- **WHEN** `Kitchen` does not answer one scan and answers the next one
- **THEN** `Kitchen` stays in the list the whole time

#### Scenario: A speaker that is gone
- **GIVEN** the speaker `Kitchen` is in the audio output list and not in the group
- **WHEN** `Kitchen` does not answer 3 scans in a row
- **THEN** the groups with `Kitchen` leave the audio output select and the sound mode list

### Requirement: A new speaker in the group starts a scan
When the group of the Apple TV gets a speaker that is not known from a scan, the driver SHALL scan
again, unless the last scan that found all known devices ended less than 15 s ago. A group with
known speakers only SHALL NOT start a scan.

#### Scenario: A new speaker is chosen on the TV
- **GIVEN** the last scan was 1 minute ago, and the speaker `Office` was plugged in after it
- **WHEN** the user adds `Office` to the group on the TV
- **THEN** the driver scans, and `Office` stays in the audio output list after it leaves the group

#### Scenario: An output is chosen on the Remote
- **WHEN** the Remote selects a group of speakers that are known from a scan
- **THEN** no AirPlay scan starts because of it
