# Tasks

## 1. The list of AirPlay speakers

- [x] 1.1 In `src/device/discovery.rs`, the scan for AirPlay outputs takes 5 s
- [x] 1.2 In `src/device/actor/playing.rs`, `MissedOutputs` keeps a known speaker until it misses 3 scans in a row; the next scan comes after 15 s or at the next connect
- [x] 1.3 In `src/device/actor/playing.rs`, a speaker in the group that is not in the list starts a scan, at least 15 s after the last scan that found all known devices
- [x] 1.4 Unit tests: `an_output_leaves_after_missed_scans_in_a_row`, `a_new_output_and_a_new_name_are_used_at_once`, `an_empty_scan_keeps_the_outputs_and_scans_again`, `a_failed_scan_scans_again_while_an_output_misses` and `a_new_speaker_in_the_group_makes_the_outputs_due`
- [x] 1.5 In `Cargo.toml` and `tools/remote-sim/Cargo.toml`, pin the ratv revision with henrikwidlund/ratv#34

## 2. Records

- [x] 2.1 Add `CHANGELOG.md` entries under Fixed
- [x] 2.2 Update the scan rules in `docs/ARCHITECTURE.md`
- [x] 2.3 Run `openspec validate --changes --strict`
- [x] 2.4 Check on a Remote with AirPlay speakers: the list stays complete after the Remote wakes, a speaker that is unplugged leaves the list, and a speaker that is plugged in shows up. No remote-sim test: the case needs speakers that come and go
