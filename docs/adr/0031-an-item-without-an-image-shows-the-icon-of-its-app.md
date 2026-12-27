# ADR 0031 — An item without an image shows the icon of its app

|                |                                                                                  |
| -------------- | -------------------------------------------------------------------------------- |
| **Status**     | Accepted                                                                         |
| **Supersedes** | — (none)                                                                         |
| **Date**       | 2026-12-27                                                                       |
| **Deciders**   | uc-intg-appletv maintainers                                                      |
| **Related**    | change `app-icon-without-artwork`, capability `media-artwork`, ADR 0015 and 0016 |

## Context

Many apps send no image for the item that plays, for example live TV apps. The media player on
the Remote then shows an empty image area.

ADR 0016 says that the driver does not add media data that the Apple TV did not send. It allows an
image that the Apple TV sent for an earlier item to stay or come back.

The Apple TV has an icon for each installed app and sends it over Companion on request (seen on
tvOS 27.3: one PNG per app, 27 apps, 1.9 MB). The Apple TV also names the app that plays the item.

## Decision

**When an item shows and the artwork rules give no image for it, the media player shows the icon
of the app that plays the item.** The driver reads the icons from the Apple TV and keeps them with
the kept images of the library artwork store (ADR 0015), named by bundle id.

**The icon never counts as an image of the item.** It is not remembered for the item, it does not
stay for the next item, and any image of the item replaces it. Without a playback state, no icon
shows.

This follows ADR 0016: the icon and the app of the item both come from the Apple TV, and the rule
is the same for every app.

Reason: a choice of the maintainer on 2026-12-26, with the details chosen on 2026-12-27.

Alternatives considered:

- **No image, as before.** Rejected: an empty image area for every item of many apps.
- **Icons from the App Store.** Rejected on 2026-12-19: a request to a server outside the home
  network for each app, and a second source that can differ from the Apple TV.
- **Bind the icon as the image of the item.** Rejected: the rules for a kept or remembered image
  would then pass an icon on to another item.

## Consequences

**Positive**

- The media player shows which app plays, also when the app sends no image.
- The artwork rules for item images do not change.

**Negative / costs**

- The driver reads one image per app when the app list is new or changed.
- The icons take disk space apart from the item images, up to the limit of the kept images of the
  library (10 MB).
- The icon can show for a moment before the first image of an item arrives.
