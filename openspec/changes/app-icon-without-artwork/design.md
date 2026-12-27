# Design

## Context

Current State Analysis, measured at commit `ebf7682` (`main`). See proposal.md - Why for the
motivation.

The image of the media player:

- `src/entities/media_player.rs:246-248` sends `Snapshot::shown_artwork`: a URL, or an image of
  the artwork store. It is the only reader of the shown image for the Remote.
- `src/device/state.rs:692-700` `shown_artwork` gives the last image only while a playback state
  is known and the image belongs to the current item or a hold is set for it.
- The artwork rules end without an image in `src/device/actor/artwork.rs`: an item with no
  metadata (`:124-129`), a fetch that finds no image (`:368-378`), a failed fetch or load
  (`show_cached_or_none`, `:436-442`), an item that waits for MRP (`wait_for_mrp_artwork`,
  `:412-430`), and an artwork update without a connection or a playback state (`:107-110`).
- The app of the item is `Snapshot::app`, a bundle id (`src/device/state.rs:227`), from MRP or
  Companion now playing.

The app list:

- `src/device/actor/playing.rs:589-648` `poll_companion` reads the app list at a connect and
  every 300 s (`POLL_INTERVAL`, `:18`), one Companion request at a time. `:684-708` `apply_apps`
  stores it (`Snapshot::set_apps`, `src/device/state.rs:810`) and saves the cache file when it
  changed. The list has the bundle id and the name of each app (`AppInfo`, `state.rs:116-119`).

The artwork store:

- `src/device/actor/mod.rs:403` gives each device a scoped store. `src/main.rs:104` sets the
  cache to 16 MB. `src/driver/manager.rs:673` clears the scope of a removed device.
- The library at `ae9b67e` (`crates/ucr-integration/src/artwork/mod.rs`) has kept images:
  `ArtworkStore::keep` (`:565`) scales an image and keeps it until `remove` (`:607`) or `clear`
  (`:514`), in the folder `kept` of the cache folder, with a limit of its own (10 MB,
  `DEFAULT_KEPT_MB`, `:77`). The cache never removes a kept image. `cached` (`:482`) gives the
  artwork of a key without a load. The rustdoc of `keep` names the banner of an app as its use.
  The driver does not use kept images today (0 calls).

The icons:

- ratv at `26a3ee7`, `AppleTv::app_details(index)` (`crates/ratv/src/apple_tv.rs:1892`): one
  request gives one app with its image and the number of apps. The index is not the place in the
  app list; the bundle id is known only from the answer. An answer above 1 MiB closes the
  Companion connection.
- Device facts (remote-sim step `app_icons`, 2026-12-26, tvOS 27.3, build 24K330): 27 apps, 27
  PNG images, 1.9 MB, 0.7 s for the walk. The maintainer looked at them: no icon has a
  transparent background.
- The driver has no call of `app_details` (0 calls); `tools/remote-sim` has one
  (`tools/remote-sim/src/oracle.rs:334`).

## Goals / Non-Goals

Goals: an item without an image shows the icon of its app; no icon request per item; icons
survive a restart; bounded disk, memory and requests.

Non-Goals: an icon while nothing plays; icons in the source list, the app select or the media
browser; an icon source other than the Apple TV (no App Store lookup, a choice of 2026-12-19).

## Decisions

### 1. The icon is a fallback at the place that reads the shown image

`Snapshot` gets the icon of an app with its bundle id (`app_icon`). The icon counts only while
its bundle id is the app of the item. A new method gives the
image for the Remote: `shown_artwork`, else the icon when a playback state is known. The media
player entity sends that. It sends the image at an artwork change and at a change of the app,
because the icon belongs to the app. A change of the app alone starts no artwork fetch. The cover rules (`Cover`, the holds, `ItemArtwork`) do not change and
never see the icon, so the icon is not remembered for an item and does not stay as "the image
of the item before".

The icon shows whenever an item shows no image, also in the short time before the first image
of an item arrives and while an item waits for MRP (a choice of the maintainer, 2026-12-27).

Alternative: show the icon only after the fetch or load ended without an image. Rejected: it
needs a new flag on every artwork path, and the image area stays empty while an item waits.

At each update that sends the image (artwork, app, power or connection) while the icon is the
image for the Remote, the actor logs
`[<name>] showing the app icon: <bundle id>` at debug. The remote-sim steps `artwork` and
`wake_artwork` read this line: they fail when the Apple TV has artwork for the item and the
driver shows the icon (a choice of the maintainer, 2026-12-27).

Alternative: bind the icon as the cover of the item. Rejected: the hold and remember rules would
then treat the icon as an image of the item, and each rule would need an exception.

### 2. The icons are kept images of the library, named by bundle id

Each icon goes to `ArtworkStore::keep` of the device scope with the key `app:<bundle id>`. The
library scales it and writes it to the folder `kept`. The driver holds no icon bytes after the
call. A choice of the maintainer, 2026-12-27.

- Scaling: `keep` fits the image in 480 x 480 with its aspect ratio, as it does for item images
  (`fit`, `artwork/mod.rs:354`; `Image::fit`, `artwork/image.rs:246`). It never enlarges. A PNG
  or JPEG that fits is kept byte for byte; a larger one keeps its format.
- No link: the Apple TV gives the icon only as bytes. The ratv session answered on 2026-12-27
  from its probe files (tvOS 27.3): each of 21 app entries has exactly four keys
  (`LocalizedAppName`, `ApplicationGenreKey`, `ApplicationTypeKey`, `ImageKey`), the content has
  `AppInfos` and `AppCountKey`, and no value is a URL, a path or an image id. The MRP field
  `icon_url` of the app was empty in all 452 places of its probe files (five apps). Not probed:
  a request with other keys, other apps over MRP, other tvOS versions. The Remote needs a URL,
  so the driver must serve the bytes.
- Disk, not memory: a restart with the same app list then needs no walk, and the driver holds
  no icons in memory on the Remote.

Alternative: the normal cache of 16 MB. Rejected: a full cache removes icons, and one missing
icon needs a whole walk.

### 3. The icon of the current app is looked up when the app changes

When `Snapshot::app` changes, and when a walk that read icons ends, the actor asks the store for
`cached("app:<bundle id>")` (a lookup in the index of the store, no load) and sets `Snapshot::app_icon`. The result
is used only if the app is still the same. The actor keeps no map of all icons.

Alternative: a map of bundle id to artwork in memory, filled at the start. Rejected: memory
for every app, for a value that is needed for one app at a time.

### 4. One walk reads all icons, after an app list read

After `apply_apps` stored a list, the actor starts a walk when no walk runs and one of these is
true: the list changed, or the list has an app without a kept icon that no walk of this driver
run asked for. The walk is one spawned task: for index 0 up to the app count, `app_details`, then
`keep` for an app of the app list with an image. A walk for a list that did not change keeps only the icons
that the store lacks. One request at a time, one image in memory at a time. A lost Companion connection
ends it with an error. A close by the driver waits for the walk: the walk holds the connection.

A walk after a list change replaces the icon of every app, so a changed icon arrives with the
next list change.
A choice of the maintainer, 2026-12-27.

Alternatives: walk only when the first item without an image shows (rejected: that item waits
for its icon), or at each driver start (rejected: 1.9 MB and one scale per app at each start).

### 5. Icons of apps that left the list are removed

When a new list no longer has a bundle id of the list before, the actor calls
`remove("app:<bundle id>")`. The cache file of the device has the list before, so this also works
after a restart.

### 6. A new ADR records the fallback

ADR 0016 says that the driver does not add media data that the Apple TV did not send. The icon
comes from the Apple TV, for the app that the Apple TV names for the item. A new ADR 0031 records
that an item without an image shows the icon of its app, and that the icon never counts as an
image of the item. A choice of the maintainer, 2026-12-27.

### Bounds

- Icon requests: one at a time; at most 256 per walk (an app count above it ends the walk at
  256, with a debug line).
- Walks: one at a time per device. After 3 failed walks in a row, no walk starts until the app
  list changes or the driver starts again.
- Memory: one icon (about 70 KB, at most 1 MiB by the frame limit of ratv) during a walk; one
  `Artwork` reference per device after it.
- Disk: the kept images of all devices, 10 MB (library default). They are on disk also when
  `UC_ARTWORK_CACHE_SIZE_MB` is `0`, which keeps only the item images in memory (a choice of the
  maintainer, 2026-12-27: documented, no code). An icon that does not fit is
  not kept: the walk logs one warning and goes on.
- Time: each request has the request timeout of ratv. The walk has no timer of its own.

## Risks / Trade-offs

Failure Mode Analysis (connection to the Apple TV, files in the data folder):

- [An icon above 1 MiB closes the Companion connection, the driver reconnects and walks again] →
  A closed connection counts as a failed walk; after 3 in a row no walk starts.
- [The Apple TV does not answer `app_details` (older tvOS)] → Same limit of 3; items show no
  image, as today.
- [A walk runs while the user presses buttons] → ratv queues each Companion request with its own
  id and matches the answer by it (`crates/ratv/src/companion/client.rs:1931-1940`), so a key
  press does not wait for the answer of an icon request. Not measured on a device.
- [The app list changes during a walk] → The walk ends with what the device has; the next list
  read starts a new walk because the list changed. A walk that started before the change can
  keep the icon of an app after its removal. Accepted: one icon, until the device is removed.
- [The app of the item leaves the app list while its lookup runs] → The lookup result can set
  the icon that is then removed, so the Remote gets a URL without an image until the app
  changes. Needs the removal of the app that plays, in the same moment. Accepted.
- [The kept folder is full or cannot be written] → `keep` fails, one warning per walk, no icon,
  item images work as before.
- [The device is removed during a walk] → The manager stops the actor, then clears the scope
  (`src/driver/manager.rs:661-677`). The walk is a task of the actor and ends with it. `keep`
  does not look at the clear of the scope (library `artwork/mod.rs:565-598`), so a `keep` that
  runs at that moment can write one icon after the clear. Accepted: one scaled icon, which the
  next removal of a device with the same key deletes.
- [The icon shows for a moment before the image of the first item] → Accepted (Decision 1).
- [An app sends an artwork id of the form `app:<bundle id>`] → It would name the same image as
  the icon of that app. Not seen; artwork ids of apps do not have this form. Accepted.
- [A changed icon keeps its URL] → The key names the image, so the URL stays the same (as for
  artwork ids, ADR 0015). The Remote may show its own cached copy. Not checked on a Remote.
- [An app without an icon] → A walk runs at each driver start for it (requests only). Accepted
  by the maintainer on 2026-12-27: every app of an Apple platform has an icon.
- [Companion alone does not name the app of a new item] → The app of the item before stays
  (as the `source` attribute does), so its icon can show until MRP names the app. Accepted;
  not checked on a device how often this happens.
- [Two Apple TVs keep the same icon twice] → Accepted: the scope of a device is what the removal
  of a device clears.

## Migration Plan

No migration: without kept icons the driver behaves as today until the first walk ends.

Verification target: unit tests of the fallback, the walk decision and the removal (default
features); remote-sim against a real Apple TV for the walk and for an item without an image
(after the maintainer's yes for each run).

## Open Questions

None. The maintainer answered four questions on 2026-12-27; the answers are in Decisions 1, 2,
4 and 6.

## Device runs

- 2026-12-27, remote-sim `--only icon_fallback`, driver at `974c08f`, first run with the Apple
  TV in standby: SKIP (no item shows).
- 2026-12-27, the same step while a live TV app played an item without artwork: PASS. The
  media player showed an image of the driver, the driver log named the app icon as the newest
  image, and the GET of the URL returned an image of 18,985 bytes. The driver log had no
  warning and no error. Not checked: how the icon looks on the screen of a Remote.
