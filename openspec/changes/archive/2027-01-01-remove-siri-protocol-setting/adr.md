# ADR Review Manifest

## ADR Review Completed

- Date: 2027-01-01
- Reviewer: uc-intg-appletv maintainers
- Change: remove-siri-protocol-setting

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0002-the-driver-builds-on-the-uc-rust-integration-library.md - the setup field is a
  field of a page of the library; removing it needs no library change.
- docs/adr/0006-companion-connects-first-and-mrp-joins-after.md - a Siri start waits for the MRP
  join as a command does; the wait for the whole join goes with the second mode.
- docs/adr/0009-setup-runs-on-the-library-device-setup-flow.md - the two pages of the flow lose
  one field; the flow does not change.
- docs/adr/0013-siri-uses-companion-mrp-is-a-fallback.md - read in full. ADR 0038 supersedes its
  second mode and the setting; the start over Companion with MRP as fallback stays in force.
- docs/adr/0019-a-fix-for-an-unseen-apple-tv-case-waits-for-device-evidence.md - the change
  removes an option and fixes no Apple TV case; a later Siri error is found with remote-sim.
- docs/adr/0022-allocation-tests-guard-the-hot-paths.md - no hot path changes: the setup, the
  read of a device and the start of a voice session.
- docs/adr/0023-tests-wait-with-one-limit.md - changed tests that wait keep `WAIT_LIMIT`.
- docs/adr/0036-the-airplay-password-is-stored-with-the-device.md - the other stored values of a
  device and their read do not change.

The other in-force ADRs (0003 to 0005, 0007, 0008, 0010 to 0012, 0015 to 0018, 0020, 0021, 0024,
0025, 0028 to 0035, 0037) were read by their titles and status rows in `docs/adr/README.md`; they
do not bear on this change.

## Repository-Level ADRs Created

- docs/adr/0038-siri-has-no-protocol-setting.md - the driver has no setting for the protocol of
  Siri, and a stored `siri_mode` is dropped. It supersedes part of ADR 0013: the second mode MRP
  only and its setting.

## Notes

ADR 0038 had the status `Proposed` until task 4.2 had checked its texts against the code: an
accepted ADR cannot be edited. Task 4.3 set it to `Accepted`.
