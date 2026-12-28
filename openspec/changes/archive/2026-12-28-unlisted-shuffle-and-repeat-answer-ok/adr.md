# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-28
- Reviewer: uc-intg-appletv maintainers
- Change: unlisted-shuffle-and-repeat-answer-ok

## In-Force ADR Context Reviewed

- docs/adr/0001-adopt-openspec.md - the workflow of this change.
- docs/adr/0004-ratv-stays-a-generic-apple-tv-library.md - no ratv work: ratv refuses a command
  that the app does not list already.
- docs/adr/0011-a-command-is-answered-when-the-device-accepts-it.md - superseded by ADR 0033 only
  for the check of shuffle and repeat before the answer. The other checks before the answer and
  the rest of ADR 0011 stay in force.
- docs/adr/0028-a-command-without-an-apple-tv-command-answers-ok.md - superseded by ADR 0033 only
  for the sentence that shuffle and repeat that the app does not list stay 501.
- docs/adr/0032-mute-toggle-presses-the-mute-key-when-the-apple-tv-cannot-set-mute.md - not
  changed: the feature list of the media player does not change while the driver runs. ADR 0033
  follows this for `shuffle` and `repeat`.

## Repository-Level ADRs Created

- docs/adr/0033-shuffle-and-repeat-that-the-app-does-not-list-answer-ok.md - shuffle and repeat
  that the app does not list are accepted, not sent and logged at info level.

## Notes

None.
