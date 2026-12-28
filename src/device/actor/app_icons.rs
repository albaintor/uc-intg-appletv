// Copyright (c) 2026 Henrik Widlund
// SPDX-License-Identifier: MPL-2.0

//! Icons of the installed apps: read from the Apple TV, kept in the artwork store, and shown
//! for an item without an image.

use super::{AppleTvActor, Ctx, IntoSpan};
use bytes::Bytes;
use log::{Level, debug, log, warn};
use ratv::Protocol;
use ucr_integration::artwork::{ArtworkError, ArtworkSource, ArtworkStore};

/// Most icon requests of one walk.
const MAX_WALK: u32 = 256;
/// Most failed walks in a row. After them no walk starts until the app list changes. Not each
/// walk that ends with an error counts, see [`failure`].
const MAX_FAILURES: u8 = 3;

/// The app icons of one device: the walk that reads them and the lookup of the shown icon.
#[derive(Debug, Default)]
pub(super) struct AppIcons {
    /// A walk runs.
    walking: bool,
    /// The app list changed and no walk has read every icon for it: the next walk reads every
    /// icon.
    changed: bool,
    /// A walk ended well for the current app list: each app has its icon, or was asked for.
    checked: bool,
    /// Failed walks in a row, as [`failure`] counts them.
    failures: u8,
    /// Bundle id of the app of the last icon lookup.
    looked_up: Option<String>,
    /// Walks that were due and had an app list, also without a connection.
    #[cfg(test)]
    due: u32,
}

impl AppIcons {
    /// True if a walk can start: none runs, no walk ended well for the current app list, and
    /// [`Self::failures`] is below [`MAX_FAILURES`].
    const fn walk_due(&self) -> bool {
        !self.walking && !self.checked && self.failures < MAX_FAILURES
    }
}

/// One answer of the Apple TV: the app at the index, as bundle id and image, and the number of
/// apps.
type Answer = (Option<(String, Option<Bytes>)>, u32);

/// What a walk did.
#[derive(Debug)]
struct Walked {
    /// Icons that the walk put into the store.
    kept: u32,
    /// The first error of the store.
    not_kept: Option<ArtworkError>,
    /// The Apple TV has more apps than [`MAX_WALK`].
    cut: bool,
}

/// Returns `true` if `e` only tells that the connection is closed or that Companion is not
/// connected. The Apple TV did not refuse the request.
const fn connection_lost(e: &ratv::Error) -> bool {
    e.is_closed() || matches!(e, ratv::Error::NotConnected(_))
}

/// The error of a walk that counts as failed, see [`MAX_FAILURES`]. `e` is the error of the
/// walk and `closed` is the reason of a closed Companion connection. `None` for a walk that
/// only lost its connection: an Apple TV that is off or not reachable is a normal case. An
/// answer above the frame limit closes the connection, and the next walk would get it again:
/// that walk counts, with the reason as its error.
fn failure<'a>(e: &'a ratv::Error, closed: Option<&'a ratv::Error>) -> Option<&'a ratv::Error> {
    if connection_lost(e) {
        closed.filter(|reason| reason.is_too_large())
    } else {
        Some(e)
    }
}

/// The key of the icon of an app in the artwork store of the device.
fn icon_key(bundle_id: &str) -> String {
    format!("app:{bundle_id}")
}

/// Read the icons with `fetch`, one request at a time, and keep those of `apps` in `art`.
/// Without `all`, nothing is read when `art` has an icon for each app: the result is `None`.
/// When `art` lacks an icon, only the icons that it lacks are kept. With `all`, every icon
/// is read and kept.
async fn walk<F>(
    fetch: F,
    art: &ArtworkStore,
    apps: &[String],
    all: bool,
) -> Result<Option<Walked>, ratv::Error>
where
    F: AsyncFn(u32) -> Result<Answer, ratv::Error>,
{
    if !all {
        let mut complete = true;
        for app in apps {
            if art.cached(&icon_key(app)).await.is_none() {
                complete = false;
                break;
            }
        }
        if complete {
            return Ok(None);
        }
    }
    let mut walked = Walked {
        kept: 0,
        not_kept: None,
        cut: false,
    };
    let mut index = 0;
    loop {
        let (app, total) = fetch(index).await?;
        let Some((bundle_id, image)) = app else { break };
        if let Some(image) = image
            && apps.contains(&bundle_id)
        {
            let key = icon_key(&bundle_id);
            if all || art.cached(&key).await.is_none() {
                match art.keep(ArtworkSource::from(image).with_key(key)).await {
                    Ok(_) => walked.kept += 1,
                    Err(e) => {
                        walked.not_kept.get_or_insert(e);
                    }
                }
            }
        }
        index += 1;
        if index >= total {
            break;
        }
        if index >= MAX_WALK {
            walked.cut = true;
            break;
        }
    }
    Ok(Some(walked))
}

impl AppleTvActor {
    /// The app list was read. `changed` tells if it differs from the list before, and `gone`
    /// has the bundle ids that left the list: their icons are removed. Starts a walk if one is
    /// needed, see [`Self::walk_app_icons`].
    pub(super) fn apps_read(&mut self, ctx: &mut Ctx<Self>, changed: bool, gone: Vec<String>) {
        if changed {
            self.icons.changed = true;
            self.icons.checked = false;
            self.icons.failures = 0;
        }
        if !gone.is_empty() {
            self.remove_app_icons(ctx, gone);
        }
        self.walk_app_icons(ctx);
    }

    /// Start a walk over the icons of the Apple TV, if one is due (see [`AppIcons::walk_due`]),
    /// the app list is not empty and Companion is open. After a changed list the walk reads
    /// every icon. Else it reads them only if the store lacks the icon of an app.
    fn walk_app_icons(&mut self, ctx: &mut Ctx<Self>) {
        if !self.icons.walk_due() || self.s.apps.is_empty() {
            return;
        }
        #[cfg(test)]
        {
            self.icons.due += 1;
        }
        let Some(tv) = self.tv.clone().filter(|tv| tv.is_open(Protocol::Companion)) else {
            return;
        };
        let all = self.icons.changed;
        self.icons.walking = true;
        self.icons.changed = false;
        let apps: Vec<String> = self.s.apps.iter().map(|a| a.bundle_id.clone()).collect();
        let art = self.art.clone();
        let fut = async move {
            let fetch = async |index| {
                let details = tv.app_details(index).await?;
                Ok((details.app.map(|a| (a.bundle_id, a.image)), details.total))
            };
            let result = walk(fetch, &art, &apps, all).await;
            // The reason is known soon after the error: the connection task has ended.
            let closed = match (&result, tv.companion()) {
                (Err(e), Some(companion)) if e.is_closed() => companion.closed().await,
                _ => None,
            };
            (result, closed)
        };
        ctx.spawn(fut.into_span(self), move |(result, closed), act, ctx| {
            act.app_icons_walked(ctx, all, result, closed.as_deref());
        });
    }

    /// A walk ended. `all` tells if it had to read every icon. When the app list changed during
    /// a walk that ended well, the walk for that list starts at once. A failed walk is tried
    /// again with the next app list read, see [`MAX_FAILURES`]. `closed` is the reason of a
    /// closed Companion connection: a failed walk that does not count is logged at info, see
    /// [`failure`]. The icon of the current app is looked up again: the walk can have kept it.
    /// Not after a walk that read nothing.
    fn app_icons_walked(
        &mut self,
        ctx: &mut Ctx<Self>,
        all: bool,
        result: Result<Option<Walked>, ratv::Error>,
        closed: Option<&ratv::Error>,
    ) {
        self.icons.walking = false;
        match result {
            Ok(walked) => {
                self.icons.failures = 0;
                // A list that changed during the walk needs its own walk.
                self.icons.checked = !self.icons.changed;
                self.walk_app_icons(ctx);
                let Some(walked) = walked else { return };
                debug!("[{}] app icons: {} kept", self.cfg.name, walked.kept);
                if walked.cut {
                    debug!(
                        "[{}] app icons: only the first {MAX_WALK} apps were read",
                        self.cfg.name
                    );
                }
                if let Some(e) = walked.not_kept {
                    warn!("[{}] app icon not kept: {e}", self.cfg.name);
                }
            }
            Err(e) => {
                let (level, e) = if let Some(e) = failure(&e, closed) {
                    self.icons.failures += 1;
                    (Level::Warn, e)
                } else {
                    (Level::Info, &e)
                };
                self.icons.changed |= all;
                log!(level, "[{}] app icons failed: {e}", self.cfg.name);
            }
        }
        self.lookup_app_icon(ctx, true);
    }

    /// Look up the icon of the app of the item in the artwork store and set it in the
    /// snapshot. Without `again`, nothing is done for the app of the last lookup. Without an
    /// app, the last lookup is forgotten.
    pub(super) fn lookup_app_icon(&mut self, ctx: &mut Ctx<Self>, again: bool) {
        let Some(app) = self.s.app.as_deref() else {
            // The next item of the app of the last lookup gets a new lookup.
            self.icons.looked_up = None;
            return;
        };
        if !again && self.icons.looked_up.as_deref() == Some(app) {
            return;
        }
        let app = app.to_owned();
        self.icons.looked_up = Some(app.clone());
        let art = self.art.clone();
        let fut = async move {
            let icon = art.cached(&icon_key(&app)).await;
            (app, icon)
        };
        ctx.spawn(fut.into_span(self), |(app, icon), act, _| {
            // Another app plays: its own lookup sets the icon. No app: the next item of this
            // app gets a new lookup.
            if act.s.app.as_deref() != Some(app.as_str()) {
                if act.icons.looked_up.as_deref() == Some(app.as_str()) {
                    act.icons.looked_up = None;
                }
                return;
            }
            let dirty = act.s.set_app_icon(icon.map(|icon| (app, icon)));
            act.emit(dirty);
        });
    }

    /// Remove the icons of the apps `gone` from the artwork store, and from the snapshot.
    fn remove_app_icons(&mut self, ctx: &mut Ctx<Self>, gone: Vec<String>) {
        if self
            .s
            .app_icon
            .as_ref()
            .is_some_and(|(app, _)| gone.contains(app))
        {
            let dirty = self.s.set_app_icon(None);
            self.emit(dirty);
        }
        if self
            .icons
            .looked_up
            .as_ref()
            .is_some_and(|app| gone.contains(app))
        {
            self.icons.looked_up = None;
        }
        let art = self.art.clone();
        let fut = async move {
            // The first error. The other icons are still removed.
            let mut failed = None;
            for app in &gone {
                if let Err(e) = art.remove(&icon_key(app)).await {
                    failed.get_or_insert(e);
                }
            }
            failed
        };
        ctx.spawn(fut.into_span(self), |failed, act, _| {
            if let Some(e) = failed {
                warn!("[{}] cannot remove an app icon: {e}", act.cfg.name);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::actor::tests::{Run, RunCtx, idle_actor, local};
    use crate::device::state::{Dirty, ShownArtwork};
    use crate::test_support::{PNG, artwork_store, until_async};
    use ratv::mrp::PlaybackState;
    use std::cell::Cell;

    /// The answer for an app with the bundle id `id`, with or without an image, of `total` apps.
    fn answer(id: &str, image: bool, total: u32) -> Answer {
        let image = image.then(|| Bytes::from_static(PNG));
        (Some((id.into(), image)), total)
    }

    fn ids(apps: &[&str]) -> Vec<String> {
        apps.iter().map(|&a| a.into()).collect()
    }

    /// A walk keeps the icons of the listed apps only, and reads nothing when the store has
    /// the icon of each app.
    #[tokio::test]
    async fn walk_keeps_the_icons_of_listed_apps() {
        let art = artwork_store();
        let calls = Cell::new(0);
        let fetch = async |index| {
            calls.set(calls.get() + 1);
            match index {
                0 => Ok(answer("a", true, 3)),
                1 => Ok(answer("other", true, 3)),
                _ => Ok(answer("b", false, 3)),
            }
        };
        let apps = ids(&["a", "b"]);
        let walked = walk(&fetch, &art, &apps, true).await.expect("walk");
        let walked = walked.expect("a walk");
        assert_eq!((1, false), (walked.kept, walked.cut));
        assert!(walked.not_kept.is_none(), "{:?}", walked.not_kept);
        assert_eq!(3, calls.get());
        assert!(art.cached(&icon_key("a")).await.is_some());
        assert!(art.cached(&icon_key("other")).await.is_none());

        // A walk that reads every icon keeps an icon that the store has again.
        let walked = walk(&fetch, &art, &apps, true).await.expect("walk");
        assert_eq!(1, walked.expect("a walk").kept);

        // The store has each icon: no request.
        calls.set(0);
        let complete = walk(&fetch, &art, &ids(&["a"]), false).await.expect("walk");
        assert!(complete.is_none());
        assert_eq!(0, calls.get());
        // An app without an icon in the store: a whole walk, which keeps only what the store
        // lacks.
        let walked = walk(&fetch, &art, &apps, false).await.expect("walk");
        assert_eq!(0, walked.expect("a walk").kept);
        assert_eq!(3, calls.get());
        // The store lacks an icon that the Apple TV has: only that icon is kept.
        let apps = ids(&["a", "other"]);
        let walked = walk(&fetch, &art, &apps, false).await.expect("walk");
        assert_eq!(1, walked.expect("a walk").kept);
        assert!(art.cached(&icon_key("other")).await.is_some());
    }

    /// An icon that the store cannot keep does not end the walk: the walk gives the first
    /// error of the store.
    #[tokio::test]
    async fn walk_goes_on_after_an_icon_that_is_not_kept() {
        let art = artwork_store();
        let fetch = async |index| {
            Ok(match index {
                0 => (Some(("a".into(), Some(Bytes::from_static(b"no image")))), 2),
                _ => answer("b", true, 2),
            })
        };
        let walked = walk(fetch, &art, &ids(&["a", "b"]), true).await;
        let walked = walked.expect("walk").expect("a walk");
        assert_eq!(1, walked.kept);
        assert!(walked.not_kept.is_some());
        assert!(art.cached(&icon_key("a")).await.is_none());
        assert!(art.cached(&icon_key("b")).await.is_some());
    }

    /// A walk ends at the first failed request, at an index without an app, and at
    /// [`MAX_WALK`] requests.
    #[tokio::test]
    async fn walk_ends() {
        let art = artwork_store();
        let apps = ids(&["a", "b"]);
        let failing = async |index| match index {
            0 => Ok(answer("a", true, 2)),
            _ => Err(ratv::Error::Disconnected),
        };
        let failed = walk(failing, &art, &apps, true).await;
        assert!(
            matches!(failed, Err(ratv::Error::Disconnected)),
            "{failed:?}"
        );
        // The icon from before the failure stays.
        assert!(art.cached(&icon_key("a")).await.is_some());

        let calls = Cell::new(0);
        let short = async |index| {
            calls.set(calls.get() + 1);
            if index == 0 {
                Ok(answer("a", true, 5))
            } else {
                Ok((None, 5))
            }
        };
        let walked = walk(short, &art, &apps, true).await.expect("walk");
        assert_eq!(1, walked.expect("a walk").kept);
        assert_eq!(2, calls.get());

        let calls = Cell::new(0);
        let many = async |_| {
            calls.set(calls.get() + 1);
            Ok(answer("x", false, 1000))
        };
        let walked = walk(many, &art, &apps, true).await.expect("walk");
        assert!(walked.expect("a walk").cut);
        assert_eq!(MAX_WALK, calls.get());
    }

    /// Which failed walk counts: each error that does not only tell of a lost connection, and
    /// a lost connection that an answer above the frame limit closed.
    #[test]
    fn failure_counts() {
        use ratv::Error;
        // The reason of a connection that an answer above the frame limit closed.
        let too_large = Error::InvalidArgument(ratv::Argument::MessageSize);
        assert!(too_large.is_too_large());
        let lost = [
            Error::Disconnected,
            Error::Closed,
            Error::NotConnected(Protocol::Companion),
        ];
        for e in &lost {
            assert!(failure(e, None).is_none(), "{e}");
            assert!(failure(e, Some(&Error::Timeout)).is_none(), "{e}");
            let counted = failure(e, Some(&too_large));
            assert!(counted.is_some_and(Error::is_too_large), "{e}");
        }
        let counted = failure(&Error::Timeout, Some(&too_large));
        assert!(matches!(counted, Some(Error::Timeout)), "{counted:?}");
        assert!(failure(&Error::Timeout, None).is_some());
    }

    /// When a walk can start: not while one runs, not after a walk that ended for the list,
    /// and not after three failed walks in a row. A walk that the lost connection ended does
    /// not count as failed. A changed list starts again.
    #[tokio::test]
    async fn walk_decision() {
        local(async {
            let actor = idle_actor("icons-decision");
            actor
                .send(RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    assert!(act.icons.walk_due());
                    act.icons.walking = true;
                    assert!(!act.icons.walk_due());

                    // The store has each icon: no new lookup for the app of the item.
                    act.s.app = Some("tv".into());
                    act.app_icons_walked(ctx, false, Ok(None), None);
                    assert_eq!(None, act.icons.looked_up);
                    act.s.app = None;
                    assert!(!act.icons.walking && act.icons.checked);
                    assert!(!act.icons.walk_due());

                    // A changed list: the next walk reads every icon. No connection, so none
                    // starts here.
                    act.apps_read(ctx, true, Vec::new());
                    assert!(act.icons.changed && act.icons.walk_due());

                    // A lost connection does not count as a failure. The walk of every icon
                    // is tried again as such.
                    let lost: [fn() -> ratv::Error; 3] = [
                        || ratv::Error::Disconnected,
                        || ratv::Error::Closed,
                        || ratv::Error::NotConnected(Protocol::Companion),
                    ];
                    for lost in lost {
                        for _ in 0..=MAX_FAILURES {
                            act.icons.changed = false;
                            act.app_icons_walked(ctx, true, Err(lost()), None);
                            assert_eq!(0, act.icons.failures);
                            assert!(act.icons.changed && !act.icons.checked);
                            assert!(act.icons.walk_due());
                        }
                    }
                    // A lost connection that an answer above the frame limit closed counts.
                    let too_large = ratv::Error::InvalidArgument(ratv::Argument::MessageSize);
                    let lost = Err(ratv::Error::Disconnected);
                    act.app_icons_walked(ctx, true, lost, Some(&too_large));
                    assert_eq!(1, act.icons.failures);
                    act.icons.failures = 0;
                    // An Apple TV that does not answer counts as a failure. A failed walk of
                    // every icon is tried again as such.
                    for failures in 1..=MAX_FAILURES {
                        act.icons.changed = false;
                        act.app_icons_walked(ctx, true, Err(ratv::Error::Timeout), None);
                        assert_eq!(failures, act.icons.failures);
                        assert!(act.icons.changed && !act.icons.checked);
                        assert_eq!(failures < MAX_FAILURES, act.icons.walk_due());
                    }
                    // A failed walk of the missing icons is not tried again as a walk of every
                    // icon.
                    // The icon of the app is looked up: the walk can have kept it before
                    // the failure.
                    act.icons.changed = false;
                    act.s.app = Some("tv".into());
                    act.app_icons_walked(ctx, false, Err(ratv::Error::Timeout), None);
                    assert!(!act.icons.changed);
                    assert_eq!(Some("tv"), act.icons.looked_up.as_deref());
                    act.s.app = None;
                    act.icons.looked_up = None;
                    act.apps_read(ctx, false, Vec::new());
                    assert!(!act.icons.walk_due());
                    act.apps_read(ctx, true, Vec::new());
                    assert_eq!(0, act.icons.failures);
                    assert!(act.icons.walk_due());

                    // A walk that ends well forgets the failures from before.
                    act.icons.failures = 2;
                    act.icons.walking = true;
                    act.app_icons_walked(ctx, false, Ok(None), None);
                    assert_eq!(0, act.icons.failures);
                    act.apps_read(ctx, true, Vec::new());

                    // The list changed during a walk: that walk does not count for it.
                    act.icons.walking = true;
                    act.icons.changed = true;
                    let walked = Walked {
                        kept: 1,
                        not_kept: None,
                        cut: false,
                    };
                    act.app_icons_walked(ctx, true, Ok(Some(walked)), None);
                    assert!(act.icons.walk_due());
                }))
                .await
                .expect("send");
        })
        .await;
    }

    /// The end of a walk starts the next walk at once only when the walk ended well and the
    /// app list changed during it.
    #[tokio::test]
    async fn walk_end_starts_the_walk_of_a_changed_list() {
        use crate::device::state::AppInfo;
        local(async {
            let actor = idle_actor("icons-next");
            actor
                .send(RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    let _ = act.s.set_apps(vec![AppInfo {
                        bundle_id: "a".into(),
                        name: "A".into(),
                    }]);
                    let walked = || Walked {
                        kept: 1,
                        not_kept: None,
                        cut: false,
                    };
                    // No connection: a due walk is counted and does not run.
                    for (changed, result, due) in [
                        (false, Ok(Some(walked())), 0),
                        (false, Ok(None), 0),
                        (true, Err(ratv::Error::Timeout), 0),
                        (true, Err(ratv::Error::Disconnected), 0),
                        (true, Ok(Some(walked())), 1),
                        (true, Ok(None), 1),
                    ] {
                        act.icons = AppIcons {
                            walking: true,
                            changed,
                            ..AppIcons::default()
                        };
                        act.app_icons_walked(ctx, true, result, None);
                        assert_eq!(due, act.icons.due, "{changed}");
                        assert_eq!(changed, act.icons.walk_due(), "{changed}");
                    }
                }))
                .await
                .expect("send");
        })
        .await;
    }

    /// The kept icon of the app of the item shows for an item without an image. When the
    /// app leaves the app list, its icon is removed.
    #[tokio::test]
    async fn icon_is_looked_up_and_removed() {
        local(async {
            let actor = idle_actor("icons-lookup");
            let art = actor
                .send(Run(|act: &mut AppleTvActor| act.art.clone()))
                .await
                .expect("send");
            let source = ArtworkSource::from(PNG).with_key(icon_key("tv"));
            let icon = art.keep(source).await.expect("kept");
            let image = || {
                let read = Run(|act: &mut AppleTvActor| act.s.image().cloned());
                actor.send(read)
            };
            actor
                .send(RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    act.s.state = Some(PlaybackState::Playing);
                    act.s.title = Some("Program".into());
                    act.s.app = Some("tv".into());
                    // The app of the item changed.
                    let _ = act.apply_now_playing(Dirty::APP, ctx);
                    assert_eq!(Some("tv"), act.icons.looked_up.as_deref());
                }))
                .await
                .expect("send");
            let shown = until_async(
                "the icon",
                || async { image().await.expect("send") },
                Option::is_some,
            )
            .await;
            assert_eq!(Some(ShownArtwork::Image(icon)), shown);
            // No new lookup for the app of the last lookup, also when the store lost the icon.
            art.remove(&icon_key("tv")).await.expect("removed");
            let again = RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                act.lookup_app_icon(ctx, false);
            });
            actor.send(again).await.expect("send");
            assert_eq!(shown, image().await.expect("send"));
            assert_eq!(shown, image().await.expect("send"));
            let source = ArtworkSource::from(PNG).with_key(icon_key("tv"));
            art.keep(source).await.expect("kept");
            let remembered = Run(|act: &mut AppleTvActor| {
                (
                    act.item_art.get(act.s.item_key()).cloned(),
                    act.s.shown_artwork().cloned(),
                )
            });
            assert_eq!((None, None), actor.send(remembered).await.expect("send"));

            actor
                .send(RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    // Another app left the list: the icon and its lookup stay.
                    act.apps_read(ctx, true, vec!["other".into()]);
                    assert!(act.s.image().is_some());
                    assert_eq!(Some("tv"), act.icons.looked_up.as_deref());

                    act.apps_read(ctx, true, vec!["tv".into()]);
                    assert_eq!(None, act.s.image());
                    assert_eq!(None, act.icons.looked_up);
                }))
                .await
                .expect("send");
            let cached = || art.cached("app:tv");
            let gone = until_async("no icon", cached, Option::is_none).await;
            assert!(gone.is_none());
        })
        .await;
    }

    /// A new app list without an app removes the icon of that app, and the next walk reads
    /// every icon. The same list again changes nothing.
    #[tokio::test]
    async fn new_app_list_removes_the_icons_of_apps_that_left() {
        use crate::device::state::AppInfo;
        local(async {
            let actor = idle_actor("icons-list");
            let art = actor
                .send(Run(|act: &mut AppleTvActor| act.art.clone()))
                .await
                .expect("send");
            for app in ["a", "b"] {
                let source = ArtworkSource::from(PNG).with_key(icon_key(app));
                art.keep(source).await.expect("kept");
            }
            let list = |ids: &[&str]| -> Vec<AppInfo> {
                (ids.iter())
                    .map(|&id| AppInfo {
                        bundle_id: id.into(),
                        name: id.to_uppercase(),
                    })
                    .collect()
            };
            let (first, second) = (list(&["a", "b"]), list(&["b"]));
            actor
                .send(RunCtx(move |act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    act.set_apps(ctx, first);
                    assert!(act.icons.changed);
                    act.icons.changed = false;
                    act.set_apps(ctx, second.clone());
                    assert!(act.icons.changed);
                    act.icons.changed = false;
                    act.set_apps(ctx, second);
                    assert!(!act.icons.changed);
                }))
                .await
                .expect("send");
            let cached = || art.cached("app:a");
            until_async("no icon of the app that left", cached, Option::is_none).await;
            assert!(art.cached("app:b").await.is_some());
        })
        .await;
    }

    /// A lookup whose app no longer plays when its result comes is not used, and the app
    /// gets a new lookup when it plays again. The end of a walk without an app forgets the
    /// last lookup too.
    #[tokio::test]
    async fn lookup_for_an_app_that_left_is_made_again() {
        local(async {
            let actor = idle_actor("icons-late");
            let art = actor
                .send(Run(|act: &mut AppleTvActor| act.art.clone()))
                .await
                .expect("send");
            let looked_up = || {
                let read = Run(|act: &mut AppleTvActor| act.icons.looked_up.clone());
                async { actor.send(read).await.expect("send") }
            };
            actor
                .send(RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    act.s.state = Some(PlaybackState::Playing);
                    act.s.app = Some("tv".into());
                    act.lookup_app_icon(ctx, false);
                    // The app leaves before the result comes.
                    act.s.app = None;
                }))
                .await
                .expect("send");
            until_async("the dropped lookup", looked_up, Option::is_none).await;

            // Another app plays when the result comes: the lookup of that app stays.
            actor
                .send(RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    act.s.app = Some("tv".into());
                    act.lookup_app_icon(ctx, false);
                    act.s.app = Some("music".into());
                    act.lookup_app_icon(ctx, false);
                }))
                .await
                .expect("send");
            // One more round trip: the actor has handled both results then.
            looked_up().await;
            assert_eq!(Some("music"), looked_up().await.as_deref());
            actor
                .send(Run(|act: &mut AppleTvActor| act.s.app = None))
                .await
                .expect("send");

            // The store gets the icon, and the app plays again.
            let source = ArtworkSource::from(PNG).with_key(icon_key("tv"));
            art.keep(source).await.expect("kept");
            actor
                .send(RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    assert_eq!(None, act.s.image());
                    act.s.app = Some("tv".into());
                    act.lookup_app_icon(ctx, false);
                }))
                .await
                .expect("send");
            let image = || {
                let read = Run(|act: &mut AppleTvActor| act.s.image().cloned());
                async { actor.send(read).await.expect("send") }
            };
            until_async("the icon", image, Option::is_some).await;

            actor
                .send(RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    assert_eq!(Some("tv"), act.icons.looked_up.as_deref());
                    act.s.app = None;
                    let walked = Walked {
                        kept: 0,
                        not_kept: None,
                        cut: false,
                    };
                    act.app_icons_walked(ctx, false, Ok(Some(walked)), None);
                    assert_eq!(None, act.icons.looked_up);
                }))
                .await
                .expect("send");

            // The lookup for an app finds no icon. A walk keeps the icon: the end of the walk
            // makes it show.
            actor
                .send(RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    act.s.app = Some("music".into());
                    act.lookup_app_icon(ctx, false);
                }))
                .await
                .expect("send");
            looked_up().await;
            assert_eq!(None, image().await);
            let source = ArtworkSource::from(PNG).with_key(icon_key("music"));
            art.keep(source).await.expect("kept");
            actor
                .send(RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<_>| {
                    act.icons.walking = true;
                    let walked = Walked {
                        kept: 1,
                        not_kept: None,
                        cut: false,
                    };
                    act.app_icons_walked(ctx, false, Ok(Some(walked)), None);
                }))
                .await
                .expect("send");
            until_async("the icon after the walk", image, Option::is_some).await;
        })
        .await;
    }
}
