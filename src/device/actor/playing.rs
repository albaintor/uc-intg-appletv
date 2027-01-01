// Copyright (c) 2026 Henrik Widlund
// SPDX-License-Identifier: MPL-2.0

//! Device state: power, now playing, Home Screen, volume, chapters, polls, the AirPlay scan and
//! the list cache.

use super::{AppleTvActor, Ctx, DeviceCache, IntoSpan, replace_handle};
use crate::device::state::{AccountInfo, AppInfo, Dirty};
use crate::device::{DeviceStatus, discovery, now};
use log::{Level, debug, log_enabled, warn};
use ratv::companion::AttentionState;
use ratv::mrp::{LanguageOption, NowPlaying, PlaybackState, next_chapter_start, same_rate};
use ratv::{AppleTv, Protocol};
use std::time::Duration;
use tokio::time::Instant;

/// Interval for the app, account and AirPlay polls.
pub(super) const POLL_INTERVAL: Duration = Duration::from_secs(300);
/// The list time is taken at the reply, so the next poll comes a bit early.
const POLL_MARGIN: Duration = Duration::from_secs(30);
/// Time until the next AirPlay scan while a known AirPlay device did not answer, and shortest time
/// between a scan and the scan for a new speaker in the group.
const SCAN_RETRY: Duration = Duration::from_secs(15);
/// A known AirPlay device that did not answer this many scans in a row leaves the list.
const MAX_MISSED_SCANS: u8 = 3;
/// Shortest time between two reads of the app list for an app that is not in it.
const MISSING_APP_INTERVAL: Duration = Duration::from_secs(10);
/// Waits before asking again when a request fails. Right after wake the device is not ready
/// and answers with an error or not at all.
const NOT_READY_RETRY: [Duration; 3] = [
    Duration::from_secs(2),
    Duration::from_secs(5),
    Duration::from_secs(10),
];
/// Screen events come in bursts. Act after the last one.
const SCREEN_SETTLE: Duration = Duration::from_millis(1500);
/// Now playing changes right after the Home Screen shows belong to the switch.
const HOME_GRACE: Duration = Duration::from_secs(1);
/// A chapter timer is kept if the new time is this close.
const CHAPTER_TIMER_MARGIN: Duration = Duration::from_millis(250);
/// Screen changes in this time after an app launch come from the launch.
const LAUNCH_GRACE: Duration = Duration::from_secs(5);

/// Now playing is cleared because the Home Screen shows, see [`AppleTvActor::clear_for_home`].
#[derive(Debug, Clone, Copy)]
pub(super) struct HomeClear {
    since: Instant,
    /// Media control flags at the clear.
    flags: Option<ratv::companion::MediaControlFlags>,
    /// [`title_key`] of the item at a wake clear. Until it plays or seeks, this item does not
    /// end the clear.
    item: Option<u64>,
}

impl HomeClear {
    /// Returns `true` if `flags` show a player and differ from the flags at the clear. After a
    /// wake from sleep, the app that owns now playing keeps its flags, so the same flags do not
    /// end the clear.
    fn ended_by(&self, flags: Option<ratv::companion::MediaControlFlags>) -> bool {
        flags.is_some_and(|f| !f.is_empty()) && flags != self.flags
    }

    /// Returns `true` if `np` keeps the clear: the item of a wake clear that does not play or
    /// seek. An update without a title counts as the same item.
    fn holds(&self, np: &NowPlaying) -> bool {
        self.item.is_some_and(|key| {
            !matches!(
                np.state,
                Some(PlaybackState::Playing | PlaybackState::Seeking)
            ) && np
                .title
                .as_deref()
                .is_none_or(|t| title_key(Some(t)) == key)
        })
    }
}

/// Key of an item title, see [`HomeClear::item`].
fn title_key(title: Option<&str>) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    std::hash::Hash::hash(&title, &mut h);
    std::hash::Hasher::finish(&h)
}

/// What the actor does when the screen settles, see [`AppleTvActor::screen_changed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Settle {
    Nothing,
    /// Clear now playing: the Home Screen, or an app without media, shows.
    Clear,
    /// Ask the Apple TV for the state again: it can keep the media controls of a paused app
    /// whose item it no longer has, and it sends no change for that.
    Read,
}

/// The action for a settled screen. `clear_active`: a clear of now playing is active. `state`:
/// the playback state. `player`: an app has media controls. `title`: the item has a title.
/// Nothing is done while an item plays. Without an item there is nothing to read again.
fn settled(clear_active: bool, state: Option<PlaybackState>, player: bool, title: bool) -> Settle {
    if clear_active || state == Some(PlaybackState::Playing) {
        Settle::Nothing
    } else if !player {
        Settle::Clear
    } else if title || state.is_some() {
        Settle::Read
    } else {
        Settle::Nothing
    }
}

/// The power state after a read that gave `answer`: the state that ratv keeps (`last`), which
/// is as new as the answer or newer, or the answer when ratv knows none.
const fn newest_power(last: AttentionState, answer: AttentionState) -> AttentionState {
    match last {
        AttentionState::Unknown => answer,
        last => last,
    }
}

impl AppleTvActor {
    /// Ask for the power state. `attempt` counts the tries, see [`NOT_READY_RETRY`]. With
    /// `then_poll`, the apps and accounts are fetched after it. Until the answer, the read is
    /// pending, see [`Self::power_pending`]. Without an open Companion it ends at once.
    pub(super) fn query_power(&mut self, ctx: &mut Ctx<Self>, attempt: usize, then_poll: bool) {
        let Some(tv) = self.tv.clone().filter(|tv| tv.is_open(Protocol::Companion)) else {
            self.power_read_failed(ctx);
            return;
        };
        let companion_gen = self.companion_gen;
        self.with_wake_rule(ctx, |act| act.power_pending = Some(companion_gen));
        ctx.spawn(
            async move { tv.power_state().await }.into_span(self),
            move |result, act, ctx| {
                if act.companion_gen != companion_gen {
                    return;
                }
                match result {
                    Ok(answer) => {
                        // The answer and the events come on two paths, in either order. ratv
                        // keeps the newer state, so its state wins over the answer.
                        let last = act
                            .tv
                            .as_ref()
                            .map_or(AttentionState::Unknown, AppleTv::last_power_state);
                        act.set_attention(ctx, newest_power(last, answer));
                    }
                    Err(e) => {
                        if let Some(&delay) = NOT_READY_RETRY.get(attempt) {
                            debug!(
                                "[{}] power state failed: {e}, asking again in {}s",
                                act.cfg.name,
                                delay.as_secs()
                            );
                            ctx.run_later(delay, move |act, ctx| {
                                if act.companion_gen == companion_gen {
                                    act.query_power(ctx, attempt + 1, then_poll);
                                }
                            });
                            return;
                        }
                        warn!("[{}] power state failed: {e}", act.cfg.name);
                        act.power_read_failed(ctx);
                    }
                }
                if then_poll {
                    act.poll_companion(ctx, 0);
                }
            },
        );
    }

    /// Read the power state that ratv keeps from the connect and from events. Ask the device only
    /// if it is not known. With `then_poll`, the apps and accounts are fetched after it.
    pub(super) fn read_power(&mut self, ctx: &mut Ctx<Self>, then_poll: bool) {
        let Some(tv) = self
            .tv
            .as_ref()
            .filter(|tv| tv.is_open(Protocol::Companion))
        else {
            return;
        };
        match tv.last_power_state() {
            AttentionState::Unknown => self.query_power(ctx, 0, then_poll),
            state => {
                self.set_attention(ctx, state);
                if then_poll {
                    self.poll_companion(ctx, 0);
                }
            }
        }
    }

    /// The read of the power state has ended without an answer. When no attention event of this
    /// Companion connection came, its power state is unknown, and the held lost ends go out, see
    /// `holds::WakeEnds::of`.
    pub(super) fn power_read_failed(&mut self, ctx: &mut Ctx<Self>) {
        self.with_wake_rule(ctx, |act| act.power_pending = None);
    }

    pub(super) fn set_attention(&mut self, ctx: &mut Ctx<Self>, state: AttentionState) {
        self.expected_power = None;
        // A state of an older connection counts as unknown.
        let last = self
            .attention
            .filter(|&(g, _)| g == self.companion_gen)
            .map_or(AttentionState::Unknown, |(_, s)| s);
        if state != last {
            debug!(
                "[{}] attention state: {state:?} (was {last:?})",
                self.cfg.name
            );
        }
        self.with_wake_rule(ctx, |act| {
            act.attention = Some((act.companion_gen, state));
            act.power_pending = None;
        });
        // A Siri session that waits for the Apple TV to wake reads the power state again.
        self.siri_power_changed();
        // Only a sleep seen on this connection counts. After a reconnect the old state is not
        // known.
        let woke = self.asleep_gen == Some(self.companion_gen) && state.is_on();
        if state != AttentionState::Unknown {
            self.asleep_gen = (state == AttentionState::Asleep).then_some(self.companion_gen);
        }
        let mut dirty = self.s.set_power(state.into());
        // tvOS wakes to the Home Screen. The app that owns now playing keeps its item and its
        // media control flags, so the flags do not show the Home Screen. Without a playback
        // state nothing shows as paused.
        if woke && self.home.is_none() && self.s.state.is_some_and(|s| s != PlaybackState::Playing)
        {
            debug!(
                "[{}] woke from sleep: clearing now playing (state {:?}, rate {:?})",
                self.cfg.name, self.s.state, self.s.rate
            );
            let item = title_key(self.s.title.as_deref());
            dirty |= self.clear_for_home(ctx, Some(item));
        }
        self.emit(dirty);
        // After the clear: the answers go through the rules of the clear.
        if woke {
            self.refresh(ctx, "the Apple TV woke");
        }
    }

    /// Ask the Apple TV for now playing and the media control flags again. The answers come as
    /// watch changes and events. One request runs at a time: a call while one runs only logs.
    /// For the result, see [`Self::refresh_done`].
    pub(super) fn refresh(&mut self, ctx: &mut Ctx<Self>, why: &str) {
        if self.status != DeviceStatus::Connected {
            return;
        }
        if self.refreshing.is_some() {
            debug!("[{}] {why}: a read of the state runs", self.cfg.name);
            return;
        }
        let Some(tv) = self.tv.clone() else { return };
        debug!("[{}] {why}: reading the state again", self.cfg.name);
        let generation = self.generation;
        self.refreshing = Some(generation);
        ctx.spawn(
            async move { tv.refresh().await }.into_span(self),
            move |result, act, ctx| act.refresh_done(ctx, generation, result),
        );
    }

    /// The [`Self::refresh`] that started at `generation` ended. A timeout that ratv reports
    /// counts like a command timeout, if the handle is still the same. ratv reports one error:
    /// a closed protocol can hide a timeout of the other one.
    fn refresh_done(
        &mut self,
        ctx: &mut Ctx<Self>,
        generation: u64,
        result: Result<(), ratv::Error>,
    ) {
        // After a `close`, the result belongs to an old connection.
        if self.refreshing != Some(generation) {
            return;
        }
        self.refreshing = None;
        if let Err(e) = result {
            // One protocol can have answered.
            debug!("[{}] state not fully read again: {e}", self.cfg.name);
            if self.generation == generation && crate::errors::timed_out(&e) {
                self.command_timed_out(ctx);
            }
        }
    }

    pub(super) fn update_now_playing(&mut self, ctx: &mut Ctx<Self>) -> Dirty {
        if let Some(since) = self
            .home
            .map(|h| h.since)
            .filter(|t| t.elapsed() < HOME_GRACE)
        {
            // Read again when the wait ends, but only if something plays: the update can also
            // still be the app from before the Home Screen.
            if !self.home_dropped {
                self.home_dropped = true;
                // The Home Screen comes from Companion, so an MRP join does not stop the timer.
                let companion_gen = self.companion_gen;
                ctx.run_later(
                    HOME_GRACE.saturating_sub(since.elapsed()),
                    move |act, ctx| {
                        act.home_dropped = false;
                        let playing = act
                            .np
                            .as_ref()
                            .is_some_and(|rx| rx.borrow().state == Some(PlaybackState::Playing));
                        if act.companion_gen == companion_gen && act.home.is_some() && playing {
                            let dirty = act.update_now_playing(ctx);
                            act.emit(dirty);
                        }
                    },
                );
            }
            return Dirty::NONE;
        }
        let companion_only = self.joining() || self.waits_first_mrp();
        let Some(rx) = &self.np else {
            return Dirty::NONE;
        };
        // After a wake clear, the device can send the old paused item again, for example after
        // an MRP reconnect. Only the title is compared: Companion data has no artist and album.
        if self.home.is_some_and(|h| h.holds(&rx.borrow())) {
            return Dirty::NONE;
        }
        if self.home.take().is_some() {
            debug!(
                "[{}] now playing again after the Home Screen",
                self.cfg.name
            );
        }
        let (state, rate) = (self.s.state, self.s.rate);
        let channel_key = self.s.channel_keys > 0;
        let dirty = if companion_only {
            let np = rx.borrow();
            // Companion alone has no title and no state for a paused item, and for a playing
            // item before its first event. Such a value does not show that nothing plays. A
            // later update uses the value: after the first MRP value, after the first state
            // wait, or when the join fails.
            if np.title.is_none() && np.state.is_none() {
                return Dirty::NONE;
            }
            self.s.update_companion_now_playing(&np)
        } else {
            self.s.update_now_playing(&rx.borrow())
        };
        self.log_playback(state, rate);
        if channel_key {
            debug!(
                "[{}] after a channel key: position {:?} at {:?}, rate {:?}, item {}",
                self.cfg.name,
                self.s.elapsed,
                self.s.elapsed_timestamp,
                self.s.rate,
                self.s.item_seq
            );
        }
        self.apply_now_playing(dirty, ctx)
    }

    /// Returns `true` while MRP is open and ratv does not have its first now playing value. The
    /// channel then holds Companion data at most: no artist, album or artwork id. Ends
    /// [`Self::mrp_first`] when ratv has the value.
    fn waits_first_mrp(&mut self) -> bool {
        if self.mrp_first && self.tv.as_ref().is_some_and(AppleTv::now_playing_known) {
            self.mrp_first = false;
        }
        self.mrp_first
    }

    /// Log a change of the playback state or rate. `state` and `rate` are the values before.
    fn log_playback(&self, state: Option<PlaybackState>, rate: Option<f32>) {
        if state != self.s.state || rate != self.s.rate {
            debug!(
                "[{}] playback: {state:?} at rate {rate:?} -> {:?} at rate {:?}",
                self.cfg.name, self.s.state, self.s.rate
            );
        }
    }

    pub(super) fn apply_now_playing(&mut self, dirty: Dirty, ctx: &mut Ctx<Self>) -> Dirty {
        // A fast forward or rewind ended on the device, for example at the end of the item.
        if self.seek.is_some()
            && dirty.any(Dirty::RATE)
            && self
                .s
                .rate
                .is_some_and(|r| same_rate(r, 0.0) || same_rate(r, 1.0))
        {
            debug!("[{}] fast forward or rewind ended", self.cfg.name);
            self.seek = None;
        }
        if dirty.any(Dirty::LANGUAGES | Dirty::LANGUAGE) && log_enabled!(Level::Debug) {
            self.log_languages();
        }
        if dirty.any(Dirty::METADATA | Dirty::ARTWORK) {
            debug!(
                "[{}] item: {:?} / {:?} / {:?}, artwork id {:?}",
                self.cfg.name, self.s.title, self.s.artist, self.s.album, self.s.artwork_id
            );
        }
        if dirty.any(Dirty::ARTWORK) {
            // `dirty` already has the flag that `update_artwork` returns.
            self.update_artwork(ctx);
        }
        if dirty.any(Dirty::APP) {
            self.lookup_app_icon(ctx, false);
        }
        // An item that waits for the first MRP value gets its fetch when the value is used.
        let dirty = dirty | self.fetch_artwork_if_wanted(ctx);
        if dirty.any(Dirty::CHAPTERS | Dirty::POSITION | Dirty::PLAYBACK) {
            self.schedule_chapter(ctx);
        }
        dirty
    }

    /// The screen changed, the driver sent the Home key, or a new connection reports no player.
    /// When the screen settles, see [`settled`]: clear now playing, or ask the Apple TV for the
    /// state again.
    pub(super) fn screen_changed(&mut self, ctx: &mut Ctx<Self>) {
        if let Some(handle) = self.timers.screen.take() {
            ctx.cancel(handle);
        }
        // Screen events come from Companion, so an MRP join does not stop the timer.
        let companion_gen = self.companion_gen;
        self.timers.screen = Some(ctx.run_later(SCREEN_SETTLE, move |act, ctx| {
            act.timers.screen = None;
            // Another screen opened after the launch: the launched app may not be in front.
            if act.launched_at.is_some_and(|t| t.elapsed() > LAUNCH_GRACE)
                && act.s.launched_app.take().is_some()
            {
                act.launched_at = None;
                act.emit(Dirty::APP);
            }
            // A closed Companion gives no flags; its close is not handled yet.
            if act.companion_gen != companion_gen
                || !act
                    .tv
                    .as_ref()
                    .is_some_and(|tv| tv.is_open(Protocol::Companion))
            {
                return;
            }
            match settled(
                act.home.is_some(),
                act.s.state,
                act.player_shown(),
                act.s.title.is_some(),
            ) {
                Settle::Clear => {
                    debug!(
                        "[{}] Home Screen: clearing now playing (state {:?}, rate {:?})",
                        act.cfg.name, act.s.state, act.s.rate
                    );
                    let dirty = act.clear_for_home(ctx, None);
                    act.emit(dirty);
                }
                // An Apple TV that sleeps is not asked: the wake reads the state.
                Settle::Read if act.asleep_gen != Some(act.companion_gen) => {
                    act.refresh(ctx, "the screen changed");
                }
                Settle::Read | Settle::Nothing => {}
            }
        }));
    }

    /// Clear now playing as on the Home Screen. An update that ends the clear shows now playing
    /// again, see [`Self::update_now_playing`]. `item` is [`HomeClear::item`], read before the
    /// clear. Callers log the reason.
    fn clear_for_home(&mut self, ctx: &mut Ctx<Self>, item: Option<u64>) -> Dirty {
        self.home = Some(HomeClear {
            since: Instant::now(),
            flags: self.tv.as_ref().and_then(AppleTv::media_controls),
            item,
        });
        let (state, rate) = (self.s.state, self.s.rate);
        let dirty = self.s.update_now_playing(&NowPlaying::default());
        self.log_playback(state, rate);
        self.apply_now_playing(dirty, ctx)
    }

    /// If no app shows a player, run the Home Screen check: now playing can still hold an old
    /// paused item. Called for each new handle. Each one adds Companion or MRP, and a new MRP
    /// connection sends now playing again.
    pub(super) fn check_no_player(&mut self, ctx: &mut Ctx<Self>) {
        let flags = self.log_media_flags("at the connect");
        if flags.is_some_and(ratv::companion::MediaControlFlags::is_empty) {
            debug!(
                "[{}] no player at the connect, checking for the Home Screen",
                self.cfg.name
            );
            self.screen_changed(ctx);
        }
    }

    /// Read the live media control flags, log them as "media control flags {when}: ..." and
    /// return them.
    pub(super) fn log_media_flags(&self, when: &str) -> Option<ratv::companion::MediaControlFlags> {
        let flags = self.tv.as_ref().and_then(AppleTv::media_controls);
        match flags {
            Some(f) => debug!("[{}] media control flags {when}: {:#x}", self.cfg.name, f.0),
            None => debug!("[{}] media control flags {when}: none", self.cfg.name),
        }
        flags
    }

    /// Returns `true` if the app that owns now playing has media controls, also when it is
    /// paused. It can stay `true` while the app is behind the Home Screen. ratv keeps the last
    /// media control flags of Companion, also those sent during the connect. `false` without an
    /// open Companion connection or if the device did not send the flags.
    fn player_shown(&self) -> bool {
        self.tv
            .as_ref()
            .and_then(AppleTv::media_controls)
            .is_some_and(|f| !f.is_empty())
    }

    /// The media control flags came: show now playing if they end the clear.
    pub(super) fn leave_home(&mut self, ctx: &mut Ctx<Self>) {
        if self
            .home
            .is_some_and(|h| h.ended_by(self.tv.as_ref().and_then(AppleTv::media_controls)))
        {
            let dirty = self.update_now_playing(ctx);
            self.emit(dirty);
        }
    }

    pub(super) fn update_volume(&mut self, ctx: &mut Ctx<Self>) -> Dirty {
        let Some(rx) = &self.volume else {
            return Dirty::NONE;
        };
        let dirty = self.s.update_volume(&rx.borrow());
        if dirty.any(Dirty::OUTPUTS) && log_enabled!(Level::Debug) {
            let outputs: Vec<(&str, &str)> = self
                .s
                .outputs
                .iter()
                .map(|o| (o.uid.as_str(), o.name.as_str()))
                .collect();
            debug!(
                "[{}] outputs: {outputs:?}, own uid: {:?}",
                self.cfg.name, self.s.own_output_uid
            );
        }
        if dirty.any(Dirty::OUTPUTS) {
            self.group_changed(ctx);
        }
        dirty
    }

    /// Current and available languages, to compare the ids.
    fn log_languages(&self) {
        let ids = |list: &[LanguageOption]| -> Vec<(Option<String>, Option<String>)> {
            list.iter()
                .map(|o| (o.identifier.clone(), o.language_tag.clone()))
                .collect()
        };
        let id =
            |o: Option<&LanguageOption>| o.map(|o| (o.identifier.clone(), o.language_tag.clone()));
        debug!(
            "[{}] audio: {:?} of {:?}, subtitles: {:?} of {:?}, auto: {}, shown: {:?}",
            self.cfg.name,
            id(self.s.audio_language.as_ref()),
            ids(&self.s.audio_languages),
            id(self.s.subtitle_language.as_ref()),
            ids(&self.s.subtitle_languages),
            self.s
                .subtitle_language
                .as_ref()
                .is_some_and(LanguageOption::is_auto),
            self.s.captions_enabled
        );
    }

    /// Update the chapter select when the next chapter starts.
    fn schedule_chapter(&mut self, ctx: &mut Ctx<Self>) {
        let delay = self.next_chapter_delay();
        // Most updates do not move the next chapter start: keep the timer.
        if let (Some(delay), Some(due), Some(_)) = (delay, self.chapter_due, &self.timers.chapter) {
            let new_due = Instant::now() + delay;
            let diff = new_due.max(due) - new_due.min(due);
            if diff < CHAPTER_TIMER_MARGIN {
                return;
            }
        }
        if let Some(handle) = self.timers.chapter.take() {
            ctx.cancel(handle);
        }
        self.chapter_due = None;
        let Some(delay) = delay else { return };
        self.chapter_due = Some(Instant::now() + delay);
        self.timers.chapter = Some(ctx.run_later(delay, |act, ctx| {
            act.timers.chapter = None;
            act.chapter_due = None;
            act.emit(Dirty::CHAPTER);
            act.schedule_chapter(ctx);
        }));
    }

    /// Time until the next chapter starts, if one starts while playing.
    fn next_chapter_delay(&self) -> Option<Duration> {
        let rate = f64::from(self.s.rate.unwrap_or(0.0));
        if rate <= 0.0 || self.s.chapters.is_empty() {
            return None;
        }
        let pos = self.s.position(now())?;
        let next = next_chapter_start(&self.s.chapters, pos)?;
        chapter_delay(next - pos, rate)
    }

    /// Fetch the apps, accounts and AirPlay devices.
    pub(super) fn poll(&mut self, ctx: &mut Ctx<Self>) {
        self.poll_companion(ctx, 0);
        self.scan_outputs(ctx);
    }

    /// Fetch the apps and accounts. `attempt` counts the tries, see [`NOT_READY_RETRY`].
    fn poll_companion(&self, ctx: &mut Ctx<Self>, attempt: usize) {
        let Some(tv) = self.tv.clone().filter(|tv| tv.is_open(Protocol::Companion)) else {
            return;
        };
        let companion_gen = self.companion_gen;
        let fetch_apps = poll_due(self.apps_fetched);
        // One after the other, so the device gets one Companion request at a time.
        let fut = async move {
            let apps = if fetch_apps {
                Some(tv.apps().await)
            } else {
                None
            };
            (apps, tv.accounts().await)
        };
        ctx.spawn(fut.into_span(self), move |(apps, accounts), act, ctx| {
            if act.companion_gen != companion_gen {
                return;
            }
            let apps_error = act.apply_apps(ctx, apps);
            let accounts_error = match accounts {
                Ok(accounts) => {
                    let accounts = accounts
                        .into_iter()
                        .map(|a| AccountInfo {
                            id: a.id,
                            name: a.name,
                        })
                        .collect();
                    let dirty = act.s.set_accounts(accounts);
                    act.emit(dirty);
                    None
                }
                Err(e) => Some(e),
            };
            if apps_error.is_none() && accounts_error.is_none() {
                return;
            }
            if let Some(&delay) = NOT_READY_RETRY.get(attempt) {
                debug!(
                    "[{}] app list: {apps_error:?}, account list: {accounts_error:?}, \
                     asking again in {}s",
                    act.cfg.name,
                    delay.as_secs()
                );
                ctx.run_later(delay, move |act, ctx| {
                    if act.companion_gen == companion_gen {
                        act.poll_companion(ctx, attempt + 1);
                    }
                });
                return;
            }
            if let Some(e) = apps_error {
                warn!("[{}] app list failed: {e}", act.cfg.name);
            }
            if let Some(e) = accounts_error {
                warn!("[{}] account list failed: {e}", act.cfg.name);
            }
        });
    }

    /// A command named an app that is not in the app list: read the list, so that a later
    /// command finds an app that was installed after the last read. At most one read per
    /// [`MISSING_APP_INTERVAL`], so a command that names a wrong app again and again does not
    /// cause a request each time. A read that fails is not tried again. The read can run at the
    /// same time as another Companion request.
    pub(super) fn read_apps_for_missing_app(&mut self, ctx: &mut Ctx<Self>) {
        if !missing_app_read_due(self.missing_app_read) {
            return;
        }
        let Some(tv) = self.tv.clone().filter(|tv| tv.is_open(Protocol::Companion)) else {
            return;
        };
        self.missing_app_read = Some(Instant::now());
        let companion_gen = self.companion_gen;
        let fut = async move { tv.apps().await };
        ctx.spawn(fut.into_span(self), move |apps, act, ctx| {
            if act.companion_gen != companion_gen {
                return;
            }
            if let Some(e) = act.apply_apps(ctx, Some(apps)) {
                debug!("[{}] app list failed: {e}", act.cfg.name);
            }
        });
    }

    /// The AirPlay group of the Apple TV changed. When it has a speaker that is not in the list of
    /// AirPlay devices, find the devices again: the speaker may be new on the network. This scan
    /// starts at least [`SCAN_RETRY`] after the end of the last scan that found all known AirPlay
    /// devices.
    fn group_changed(&mut self, ctx: &mut Ctx<Self>) {
        let listed = |uid: &str| self.s.airplay_devices.iter().any(|(u, _)| u == uid);
        let new_speaker = self.s.grouped_uids().any(|uid| !listed(uid));
        if new_speaker
            && self
                .outputs_scanned
                .is_some_and(|t| t.elapsed() >= SCAN_RETRY)
        {
            self.outputs_scanned = None;
            self.scan_outputs(ctx);
        }
    }

    /// Find the AirPlay devices that can join the group, if the last scan is too old.
    pub(super) fn scan_outputs(&mut self, ctx: &mut Ctx<Self>) {
        let Some(tv) = self.tv.as_ref() else { return };
        if self.timers.scan.is_some() || !poll_due(self.outputs_scanned) {
            return;
        }
        if let Some(retry) = self.timers.scan_retry.take() {
            ctx.cancel(retry);
        }
        let generation = self.generation;
        if tv.is_open(Protocol::Mrp) {
            let own_uid = self.s.own_output_uid.clone();
            self.timers.scan = Some(
                ctx.spawn(
                    async move { discovery::scan_airplay_outputs(own_uid.as_deref()).await }
                        .into_span(self),
                    move |result, act, ctx| {
                        act.timers.scan = None;
                        match result {
                            Ok(devices) if act.generation == generation => {
                                act.outputs_found(ctx, devices);
                            }
                            Ok(_) => {}
                            Err(e) => {
                                warn!("[{}] AirPlay scan failed: {e}", act.cfg.name);
                                if act.generation == generation {
                                    act.scan_failed(ctx);
                                }
                            }
                        }
                    },
                ),
            );
        }
    }

    /// Use the AirPlay devices of a scan. A known device that did not answer stays in the list
    /// until it missed [`MAX_MISSED_SCANS`] scans: mDNS uses UDP, and an answer can get lost, most
    /// of all right after the Remote woke. Until then, the next scan comes after [`SCAN_RETRY`],
    /// or at the next connect.
    fn outputs_found(&mut self, ctx: &mut Ctx<Self>, found: Vec<(String, String)>) {
        debug!("[{}] AirPlay devices: {found:?}", self.cfg.name);
        let devices = self.missed_outputs.keep(&self.s.airplay_devices, found);
        if self.missed_outputs.is_empty() {
            self.outputs_scanned = Some(Instant::now());
        } else {
            debug!(
                "[{}] no answer from {:?}",
                self.cfg.name, self.missed_outputs
            );
            self.outputs_scanned = None;
            self.retry_scan(ctx);
        }
        let dirty = self.s.set_airplay_devices(devices);
        if !dirty.is_empty() {
            self.save_cache();
            self.emit(dirty);
        }
    }

    /// An AirPlay scan failed, for example because the network is not ready yet after the Remote
    /// woke. The list stays. While a known device misses, the next scan comes after
    /// [`SCAN_RETRY`].
    fn scan_failed(&mut self, ctx: &mut Ctx<Self>) {
        if !self.missed_outputs.is_empty() {
            self.retry_scan(ctx);
        }
    }

    /// Scan again after [`SCAN_RETRY`].
    fn retry_scan(&mut self, ctx: &mut Ctx<Self>) {
        let retry = ctx.run_later(SCAN_RETRY, |act, ctx| {
            act.timers.scan_retry = None;
            act.scan_outputs(ctx);
        });
        replace_handle(ctx, &mut self.timers.scan_retry, retry);
    }

    /// Store the fetched apps, see [`Self::set_apps`]. Returns the error, if the fetch failed.
    fn apply_apps(
        &mut self,
        ctx: &mut Ctx<Self>,
        result: Option<Result<Vec<ratv::companion::App>, ratv::Error>>,
    ) -> Option<ratv::Error> {
        match result {
            Some(Ok(apps)) => {
                self.apps_fetched = Some(Instant::now());
                let apps = apps
                    .into_iter()
                    .map(|a| AppInfo {
                        bundle_id: a.bundle_id,
                        name: a.name,
                    })
                    .collect();
                self.set_apps(ctx, apps);
                None
            }
            Some(Err(e)) => Some(e),
            None => None,
        }
    }

    /// Store the app list `apps` of the Apple TV, and read or remove app icons for it, see
    /// [`Self::apps_read`].
    pub(super) fn set_apps(&mut self, ctx: &mut Ctx<Self>, apps: Vec<AppInfo>) {
        let gone = apps_gone(&self.s.apps, &apps);
        let dirty = self.s.set_apps(apps);
        let changed = !dirty.is_empty();
        if changed {
            self.save_cache();
            self.emit(dirty);
        }
        self.apps_read(ctx, changed, gone);
    }

    fn save_cache(&self) {
        let cache = DeviceCache {
            apps: self.s.apps.clone(),
            airplay_devices: self.s.airplay_devices.clone(),
        };
        self.ctx.store.save_cache(self.key.clone(), cache);
    }
}

/// Known AirPlay devices that did not answer the last scans: the uid and the number of scans.
#[derive(Debug, Default)]
pub(super) struct MissedOutputs(Vec<(String, u8)>);

impl MissedOutputs {
    /// `true` if all known devices answered the last scan.
    const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Count the devices of `known` that are not in `found`, the result of a new scan. Returns
    /// `found` with those of them that stay, because they missed fewer than [`MAX_MISSED_SCANS`]
    /// scans in a row.
    fn keep(
        &mut self,
        known: &[(String, String)],
        mut found: Vec<(String, String)>,
    ) -> Vec<(String, String)> {
        let before = std::mem::take(&mut self.0);
        for (uid, name) in known {
            if found.iter().any(|(u, _)| u == uid) {
                continue;
            }
            let scans = before.iter().find(|(u, _)| u == uid).map_or(0, |(_, n)| *n) + 1;
            if scans < MAX_MISSED_SCANS {
                self.0.push((uid.clone(), scans));
                found.push((uid.clone(), name.clone()));
            }
        }
        found
    }
}

/// The bundle ids of `before` that `now` does not have.
fn apps_gone(before: &[AppInfo], now: &[AppInfo]) -> Vec<String> {
    let listed = |id: &str| now.iter().any(|a| a.bundle_id == id);
    (before.iter())
        .filter(|a| !listed(&a.bundle_id))
        .map(|a| a.bundle_id.clone())
        .collect()
}

/// `true` if a list fetched at `last` is old enough to fetch again. `None` means not fetched yet.
fn poll_due(last: Option<Instant>) -> bool {
    last.is_none_or(|t| t.elapsed() + POLL_MARGIN >= POLL_INTERVAL)
}

/// `true` if the last read of the app list for an app that is not in it started at `last` and
/// the next one may start. `None` means no such read yet.
fn missing_app_read_due(last: Option<Instant>) -> bool {
    last.is_none_or(|t| t.elapsed() >= MISSING_APP_INTERVAL)
}

/// Time until the next chapter, or `None` if it is not a valid duration.
fn chapter_delay(distance: f64, rate: f64) -> Option<Duration> {
    Duration::try_from_secs_f64((distance / rate).max(0.5)).ok()
}

/// A message that saves the cache file now.
#[cfg(test)]
pub(crate) fn save_cache_now() -> crate::device::DeviceMsg {
    crate::device::DeviceMsg::Run(Box::new(|act, _| act.save_cache()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::actor::tests::{RunCtx, idle_actor, local};
    use crate::device::state::Power;
    use tokio::sync::watch;

    /// The app list is read for an app that is not in it at most once per
    /// [`MISSING_APP_INTERVAL`].
    #[tokio::test(start_paused = true)]
    async fn missing_app_read_waits_for_its_interval() {
        assert!(missing_app_read_due(None));
        let read = Instant::now();
        assert!(!missing_app_read_due(Some(read)));
        tokio::time::advance(MISSING_APP_INTERVAL / 2).await;
        assert!(!missing_app_read_due(Some(read)));
        tokio::time::advance(MISSING_APP_INTERVAL / 2).await;
        assert!(missing_app_read_due(Some(read)));
    }

    fn outputs(uids: &[&str]) -> Vec<(String, String)> {
        (uids.iter())
            .map(|&uid| (uid.to_owned(), uid.to_lowercase()))
            .collect()
    }

    /// A device that misses a scan stays. It leaves after [`MAX_MISSED_SCANS`] scans in a row, and
    /// an answer starts the count again.
    #[test]
    fn an_output_leaves_after_missed_scans_in_a_row() {
        let mut missed = MissedOutputs::default();
        let known = outputs(&["A", "B"]);
        assert_eq!(known, missed.keep(&known, known.clone()));
        assert!(missed.is_empty());

        for _ in 1..MAX_MISSED_SCANS {
            assert_eq!(known, missed.keep(&known, outputs(&["A"])));
            assert!(!missed.is_empty());
        }
        assert_eq!(known, missed.keep(&known, known.clone()), "B answered");
        assert!(missed.is_empty());

        for _ in 1..MAX_MISSED_SCANS {
            assert_eq!(known, missed.keep(&known, outputs(&["A"])));
        }
        assert_eq!(outputs(&["A"]), missed.keep(&known, outputs(&["A"])));
        assert!(missed.is_empty(), "B is not known anymore");
    }

    /// A new device and a new name are used at once.
    #[test]
    fn a_new_output_and_a_new_name_are_used_at_once() {
        let mut missed = MissedOutputs::default();
        let found = vec![
            ("A".to_owned(), "new name".to_owned()),
            ("C".to_owned(), "c".to_owned()),
        ];
        let kept = missed.keep(&outputs(&["A"]), found.clone());
        assert_eq!(found, kept);
        assert!(missed.is_empty());
    }

    /// The list stays after an empty scan, and the next scan comes after [`SCAN_RETRY`] or at the
    /// next connect. After [`MAX_MISSED_SCANS`] empty scans in a row, the list is empty.
    #[tokio::test]
    async fn an_empty_scan_keeps_the_outputs_and_scans_again() {
        local(async {
            let actor = idle_actor("outputs-empty-scan");
            actor
                .send(RunCtx(
                    |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                        let known = outputs(&["A", "B"]);
                        act.outputs_found(ctx, known.clone());
                        assert_eq!(known, act.s.airplay_devices);
                        assert!(act.outputs_scanned.is_some());
                        assert!(act.timers.scan_retry.is_none());

                        for _ in 1..MAX_MISSED_SCANS {
                            act.outputs_found(ctx, Vec::new());
                            assert_eq!(known, act.s.airplay_devices);
                            assert!(poll_due(act.outputs_scanned), "scan at the next connect");
                            assert!(act.timers.scan_retry.is_some());
                        }
                        act.outputs_found(ctx, Vec::new());
                        assert_eq!(outputs(&[]), act.s.airplay_devices);
                        assert!(act.outputs_scanned.is_some());
                    },
                ))
                .await
                .expect("send");
        })
        .await;
    }

    /// A failed scan keeps the list. While a known device misses, the next scan comes after
    /// [`SCAN_RETRY`]; without a miss, the poll rule stays.
    #[tokio::test]
    async fn a_failed_scan_scans_again_while_an_output_misses() {
        local(async {
            let actor = idle_actor("outputs-failed-scan");
            actor
                .send(RunCtx(
                    |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                        let known = outputs(&["A", "B"]);
                        act.outputs_found(ctx, known.clone());
                        act.scan_failed(ctx);
                        assert!(act.timers.scan_retry.is_none(), "no miss");
                        assert!(act.outputs_scanned.is_some());

                        act.outputs_found(ctx, outputs(&["A"]));
                        // A scan start cancels the retry.
                        let retry = act.timers.scan_retry.take().expect("retry");
                        ctx.cancel(retry);
                        act.scan_failed(ctx);
                        assert!(act.timers.scan_retry.is_some(), "B misses");
                        assert!(poll_due(act.outputs_scanned));
                        assert_eq!(known, act.s.airplay_devices);

                        // The failed scan does not count as a miss: B missed 2 scans.
                        act.outputs_found(ctx, outputs(&["A"]));
                        assert_eq!(known, act.s.airplay_devices);
                    },
                ))
                .await
                .expect("send");
        })
        .await;
    }

    /// A speaker in the group that is not in the list makes the list old, but not right after a
    /// scan. A speaker of the list does not.
    #[tokio::test(start_paused = true)]
    async fn a_new_speaker_in_the_group_makes_the_outputs_due() {
        local(async {
            let actor = idle_actor("outputs-group-change");
            let changed = |uid: &'static str| {
                RunCtx(move |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                    let mut speaker = ratv::mrp::OutputDevice::default();
                    speaker.uid = uid.to_owned();
                    act.s.outputs = vec![speaker];
                    act.group_changed(ctx);
                    poll_due(act.outputs_scanned)
                })
            };
            let scanned = RunCtx(|act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                act.outputs_found(ctx, outputs(&["A"]));
            });
            actor.send(scanned).await.expect("send");
            assert!(!actor.send(changed("B")).await.expect("send"), "just now");
            tokio::time::advance(SCAN_RETRY).await;
            assert!(!actor.send(changed("A")).await.expect("send"), "listed");
            assert!(actor.send(changed("B")).await.expect("send"), "new");
        })
        .await;
    }

    /// The apps that left the app list: the icons of these apps are removed.
    #[test]
    fn apps_gone_are_those_only_in_the_list_before() {
        let apps = |ids: &[&str]| -> Vec<AppInfo> {
            (ids.iter())
                .map(|&id| AppInfo {
                    bundle_id: id.into(),
                    name: id.to_uppercase(),
                })
                .collect()
        };
        let before = apps(&["a", "b", "c"]);
        assert_eq!(vec!["a", "c"], apps_gone(&before, &apps(&["b", "d"])));
        let none = Vec::<String>::new();
        assert_eq!(none, apps_gone(&before, &before));
        assert_eq!(none, apps_gone(&[], &before));
        assert_eq!(vec!["a", "b", "c"], apps_gone(&before, &[]));
    }

    /// The state that ratv keeps wins over a power read answer: an event that came before the
    /// answer reached the actor is as new or newer. Without a kept state, the answer counts.
    #[test]
    fn power_read_takes_the_state_that_ratv_keeps() {
        use AttentionState::{Asleep, Awake, Unknown};
        for (last, answer, want) in [
            (Asleep, Awake, Asleep),
            (Awake, Asleep, Awake),
            (Unknown, Asleep, Asleep),
            (Unknown, Awake, Awake),
            (Unknown, Unknown, Unknown),
            (Asleep, Unknown, Asleep),
        ] {
            assert_eq!(want, newest_power(last, answer), "{last:?} {answer:?}");
        }
    }

    /// A settled screen clears only without a player, and reads again only an item that does
    /// not play.
    #[test]
    fn settled_screen_clears_or_reads_again() {
        use Settle::{Clear, Nothing, Read};
        let (paused, stopped, playing) = (
            Some(PlaybackState::Paused),
            Some(PlaybackState::Stopped),
            Some(PlaybackState::Playing),
        );
        // A clear is active, playback state, an app has media controls, a title, the action.
        for (i, (clear_active, state, player, title, want)) in [
            (false, paused, false, true, Clear),
            (false, None, false, false, Clear),
            (false, paused, true, true, Read),
            (false, stopped, true, false, Read),
            (false, None, true, true, Read),
            (false, None, true, false, Nothing),
            (false, playing, true, true, Nothing),
            (false, playing, false, true, Nothing),
            (true, paused, true, true, Nothing),
            (true, paused, false, true, Nothing),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(want, settled(clear_active, state, player, title), "row {i}");
        }
    }

    #[test]
    fn home_clear_ends_only_on_new_player_flags() {
        use ratv::companion::MediaControlFlags as F;
        let clear = |flags| HomeClear {
            since: Instant::now(),
            flags,
            item: None,
        };
        let shown = Some(F(0x633));
        assert!(clear(None).ended_by(shown));
        assert!(clear(Some(F(0))).ended_by(shown));
        assert!(clear(Some(F(0x603))).ended_by(shown));
        assert!(!clear(shown).ended_by(shown));
        assert!(!clear(None).ended_by(Some(F(0))));
        assert!(!clear(Some(F(0x633))).ended_by(None));
    }

    #[test]
    fn wake_clear_holds_the_same_item_that_does_not_play() {
        let np = |title: Option<&str>, state| {
            let mut np = NowPlaying::default();
            np.title = title.map(Into::into);
            np.state = Some(state);
            np
        };
        let wake = HomeClear {
            since: Instant::now(),
            flags: None,
            item: Some(title_key(Some("old"))),
        };
        let home = HomeClear { item: None, ..wake };
        assert!(wake.holds(&np(Some("old"), PlaybackState::Paused)));
        assert!(wake.holds(&np(None, PlaybackState::Paused)));
        assert!(!wake.holds(&np(Some("new"), PlaybackState::Paused)));
        assert!(!wake.holds(&np(Some("old"), PlaybackState::Playing)));
        assert!(!wake.holds(&np(None, PlaybackState::Playing)));
        assert!(!wake.holds(&np(Some("old"), PlaybackState::Seeking)));
        assert!(!home.holds(&np(Some("old"), PlaybackState::Paused)));
        // The value of ratv when nothing plays after Home.
        assert!(wake.holds(&NowPlaying::default()));
        assert!(!home.holds(&NowPlaying::default()));
    }

    /// tvOS wakes to the Home Screen: a wake from sleep clears an item that does not play.
    #[tokio::test]
    async fn wake_from_sleep_clears_an_item_that_does_not_play() {
        local(async {
            use AttentionState::{Asleep, Awake, Idle, Screensaver};
            let (paused, stopped, playing) = (
                Some(PlaybackState::Paused),
                Some(PlaybackState::Stopped),
                Some(PlaybackState::Playing),
            );
            // Asleep on this connection, playback state, a clear is active, new attention state,
            // cleared.
            let rows = [
                (true, paused, false, Awake, true),
                (true, paused, false, Screensaver, true),
                (true, paused, false, Idle, true),
                (true, stopped, false, Awake, true),
                (true, playing, false, Awake, false),
                (true, None, false, Awake, false),
                (true, paused, true, Awake, false),
                (true, paused, false, Asleep, false),
                (true, paused, false, AttentionState::Unknown, false),
                (false, paused, false, Awake, false),
            ];
            let actor = idle_actor("wake-clear");
            actor
                .send(RunCtx(
                    move |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                        let earlier = HomeClear {
                            since: Instant::now(),
                            flags: None,
                            item: None,
                        };
                        for (i, (asleep, state, home, to, cleared)) in rows.into_iter().enumerate()
                        {
                            act.home = home.then_some(earlier);
                            act.asleep_gen = asleep.then_some(act.companion_gen);
                            act.s.state = state;
                            act.s.title = Some("old".into());
                            act.set_attention(ctx, to);
                            let changed =
                                act.home.map(|h| h.since) != home.then_some(earlier.since);
                            let got = (act.s.title.as_deref(), act.s.state, act.s.power, changed);
                            let want = if cleared {
                                (None, None, Power::On, true)
                            } else {
                                (Some("old"), state, Power::from(to), false)
                            };
                            assert_eq!(want, got, "row {i}");
                        }
                        // A sleep seen on an older connection is not a wake.
                        act.home = None;
                        act.asleep_gen = Some(act.companion_gen.wrapping_sub(1));
                        act.s.state = paused;
                        act.s.title = Some("old".into());
                        act.set_attention(ctx, Awake);
                        assert_eq!(Some("old"), act.s.title.as_deref(), "older connection");
                    },
                ))
                .await
                .expect("send");
        })
        .await;
    }

    /// Without a connection nothing is asked. A close resets the flag of a running request.
    #[tokio::test]
    async fn refresh_needs_a_connection_and_close_resets_it() {
        local(async {
            let actor = idle_actor("refresh");
            actor
                .send(RunCtx(
                    |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                        act.refresh(ctx, "test");
                        assert_eq!(None, act.refreshing, "not connected");
                        act.refreshing = Some(act.generation);
                        act.close(ctx);
                        assert_eq!(None, act.refreshing, "closed");
                    },
                ))
                .await
                .expect("send");
        })
        .await;
    }

    /// Only the result of the running request counts, and a timeout only on the same handle.
    #[tokio::test]
    async fn refresh_result_counts_a_timeout_only_on_the_same_handle() {
        local(async {
            let actor = idle_actor("refresh-done");
            actor
                .send(RunCtx(
                    |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                        let no_answer = || Err(ratv::Error::NoAnswer("x"));
                        let generation = act.generation;
                        let state =
                            |act: &AppleTvActor| (act.refreshing, act.command_timeouts.len());

                        // A result from before a close, with a newer request running.
                        act.refreshing = Some(generation + 1);
                        act.refresh_done(ctx, generation, no_answer());
                        assert_eq!((Some(generation + 1), 0), state(act), "old result");

                        act.refreshing = Some(generation);
                        act.refresh_done(ctx, generation, Ok(()));
                        assert_eq!((None, 0), state(act), "answer");

                        act.refreshing = Some(generation);
                        act.refresh_done(ctx, generation, Err(ratv::Error::Closed));
                        assert_eq!((None, 0), state(act), "closed protocol");

                        act.refreshing = Some(generation);
                        act.refresh_done(ctx, generation, no_answer());
                        assert_eq!((None, 1), state(act), "no answer");

                        // A new handle came while the request ran.
                        act.refreshing = Some(generation);
                        act.generation += 1;
                        act.refresh_done(ctx, generation, no_answer());
                        assert_eq!((None, 1), state(act), "new handle");
                    },
                ))
                .await
                .expect("send");
        })
        .await;
    }

    /// The attention events in order: only the first on state after a sleep is a wake.
    #[tokio::test]
    async fn wake_needs_a_sleep_before_it() {
        local(async {
            use AttentionState::{Asleep, Awake, Unknown};
            let actor = idle_actor("wake-order");
            actor
                .send(RunCtx(
                    |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                        let mut run = |act: &mut AppleTvActor, events: &[AttentionState]| {
                            act.home = None;
                            act.asleep_gen = None;
                            act.s.state = Some(PlaybackState::Paused);
                            act.s.title = Some("old".into());
                            for &e in events {
                                act.set_attention(ctx, e);
                            }
                            act.s.title.is_none()
                        };
                        assert!(run(act, &[Asleep, Awake]), "sleep, wake");
                        assert!(run(act, &[Asleep, Asleep, Awake]), "sleep twice");
                        assert!(run(act, &[Asleep, Unknown, Awake]), "unknown between");
                        assert!(!run(act, &[Awake]), "no sleep");
                        // After a wake, a new paused item and one more on state: not a wake.
                        assert!(run(act, &[Asleep, Awake]));
                        act.home = None;
                        act.s.state = Some(PlaybackState::Paused);
                        act.s.title = Some("new".into());
                        act.set_attention(ctx, Awake);
                        assert_eq!(Some("new"), act.s.title.as_deref(), "second on state");
                    },
                ))
                .await
                .expect("send");
        })
        .await;
    }

    /// After a wake clear, the same paused item sent again keeps the clear, also as Companion
    /// data without the artist. A new item or play ends it. A Home Screen clear ends on any
    /// update.
    #[tokio::test]
    async fn wake_clear_holds_until_the_item_changes_or_plays() {
        local(async {
            let actor = idle_actor("wake-hold");
            actor
                .send(RunCtx(
                    |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                        let item = |title: &str, state| {
                            let mut np = NowPlaying::default();
                            np.title = Some(title.into());
                            np.state = Some(state);
                            np
                        };
                        let mut with_artist = item("old", PlaybackState::Paused);
                        with_artist.artist = Some("band".into());
                        let (tx, rx) = watch::channel(with_artist);
                        act.np = Some(rx);
                        let clear = |act: &mut AppleTvActor,
                                     ctx: &mut Ctx<AppleTvActor>,
                                     wake: bool| {
                            act.home = None;
                            act.s.update_now_playing(&tx.borrow());
                            if wake {
                                act.asleep_gen = Some(act.companion_gen);
                                act.set_attention(ctx, AttentionState::Awake);
                            } else {
                                let dirty = act.clear_for_home(ctx, None);
                                act.emit(dirty);
                            }
                            assert_eq!(None, act.s.title, "cleared");
                            // Past the grace time.
                            let since = Instant::now().checked_sub(HOME_GRACE * 2).expect("time");
                            act.home = act.home.map(|h| HomeClear { since, ..h });
                        };
                        let send = |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>, np| {
                            tx.send_replace(np);
                            act.update_now_playing(ctx);
                            (act.s.title.clone(), act.home.is_some())
                        };

                        clear(act, ctx, true);
                        let same = send(act, ctx, item("old", PlaybackState::Paused));
                        assert_eq!((None, true), same, "same paused item");
                        let new = send(act, ctx, item("new", PlaybackState::Paused));
                        assert_eq!((Some("new".into()), false), new, "new item");

                        tx.send_replace(item("old", PlaybackState::Paused));
                        clear(act, ctx, true);
                        let plays = send(act, ctx, item("old", PlaybackState::Playing));
                        assert_eq!((Some("old".into()), false), plays, "same item plays");

                        tx.send_replace(item("old", PlaybackState::Paused));
                        clear(act, ctx, false);
                        let home = send(act, ctx, item("old", PlaybackState::Paused));
                        assert_eq!((Some("old".into()), false), home, "Home Screen clear");
                    },
                ))
                .await
                .expect("send");
        })
        .await;
    }

    /// While MRP joins, a Companion value with no title and no state keeps the item. A value
    /// with data is used. After the join, the empty value clears the item.
    #[tokio::test]
    async fn empty_companion_value_keeps_the_item_while_mrp_joins() {
        local(async {
            let actor = idle_actor("join-empty");
            actor
                .send(RunCtx(
                    |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                        let mut old = NowPlaying::default();
                        old.title = Some("old".into());
                        old.artist = Some("band".into());
                        old.state = Some(PlaybackState::Playing);
                        let (tx, rx) = watch::channel(old);
                        act.np = Some(rx);
                        act.update_now_playing(ctx);
                        assert_eq!(Some("old"), act.s.title.as_deref());

                        act.mrp_join.send_replace(Some(Instant::now()));
                        tx.send_replace(NowPlaying::default());
                        assert_eq!(Dirty::NONE, act.update_now_playing(ctx), "empty value");
                        assert_eq!(Some("old"), act.s.title.as_deref());
                        assert_eq!(Some(PlaybackState::Playing), act.s.state);

                        let mut paused = NowPlaying::default();
                        paused.state = Some(PlaybackState::Paused);
                        tx.send_replace(paused);
                        assert!(act.update_now_playing(ctx).any(Dirty::PLAYBACK));
                        assert_eq!(Some("old"), act.s.title.as_deref(), "state only");
                        assert_eq!(Some("band"), act.s.artist.as_deref());

                        act.end_mrp_join();
                        tx.send_replace(NowPlaying::default());
                        assert!(act.update_now_playing(ctx).any(Dirty::METADATA));
                        assert_eq!(None, act.s.title, "after the join");
                    },
                ))
                .await
                .expect("send");
        })
        .await;
    }

    /// Before the first MRP value, a Companion value for the same title keeps the MRP fields, and
    /// a value with no title and no state keeps the item. After it, the same values replace them.
    #[tokio::test]
    async fn companion_value_keeps_the_mrp_fields_before_the_first_mrp_value() {
        local(async {
            let actor = idle_actor("first-mrp");
            actor
                .send(RunCtx(
                    |act: &mut AppleTvActor, ctx: &mut Ctx<AppleTvActor>| {
                        let mut old = NowPlaying::default();
                        old.title = Some("old".into());
                        old.artist = Some("band".into());
                        old.state = Some(PlaybackState::Playing);
                        let (tx, rx) = watch::channel(old);
                        act.np = Some(rx);
                        act.update_now_playing(ctx);
                        assert_eq!(Some("band"), act.s.artist.as_deref());

                        let mut companion = NowPlaying::default();
                        companion.title = Some("old".into());
                        companion.state = Some(PlaybackState::Playing);

                        act.mrp_first = true;
                        tx.send_replace(companion.clone());
                        assert_eq!(Dirty::NONE, act.update_now_playing(ctx), "same title");
                        assert_eq!(Some("band"), act.s.artist.as_deref());
                        tx.send_replace(NowPlaying::default());
                        assert_eq!(Dirty::NONE, act.update_now_playing(ctx), "empty value");
                        assert_eq!(Some("old"), act.s.title.as_deref());
                        assert!(act.mrp_first, "no handle that knows now playing");

                        act.mrp_first = false;
                        tx.send_replace(companion);
                        assert!(act.update_now_playing(ctx).any(Dirty::METADATA));
                        assert_eq!(None, act.s.artist, "after the first MRP value");
                        assert_eq!(Some("old"), act.s.title.as_deref());
                    },
                ))
                .await
                .expect("send");
        })
        .await;
    }

    #[test]
    fn chapter_delay_is_valid() {
        assert_eq!(Some(Duration::from_secs(10)), chapter_delay(20.0, 2.0));
        assert_eq!(Some(Duration::from_millis(500)), chapter_delay(0.1, 1.0));
        assert_eq!(None, chapter_delay(f64::INFINITY, 1.0));
        assert_eq!(None, chapter_delay(1e300, 1e-10));
    }
}
