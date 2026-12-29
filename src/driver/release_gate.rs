// Copyright (c) 2026 Henrik Widlund
// SPDX-License-Identifier: MPL-2.0

//! The release gate of one Apple TV: it decides who tells the device actor that a standby ended
//! before it was seen, the link or a command handler.
//!
//! The link and a command handler run as two tasks, and nothing orders their messages to the
//! actor. The command that woke the Remote must reach the actor after
//! [`DeviceMsg::StandbyEnded`]: that message ends the long runs that send, so a run that started
//! before it loses its steps after the first.
//!
//! The gate has its own [`Wanted`] of the device, which counts the releases that the gate has
//! not given out. The link and the command handlers of the device share it. Whoever locks the
//! gate first and finds a release while the device is wanted takes the release and sends
//! `StandbyEnded`, while the gate is locked. A handler queues its command before it unlocks it, so
//! the link cannot put its message between the two.
//!
//! A handler takes a release only while the device is wanted. While the standby goes on, the
//! release stays in the gate. If the link looks first, it sends [`DeviceMsg::Disconnect`] from its
//! own count and takes the releases of the gate as seen. If a wake comes first, the first handler
//! after it, or the link, finds the release.
//!
//! [`DeviceMsg::StandbyEnded`]: crate::device::DeviceMsg::StandbyEnded
//! [`DeviceMsg::Disconnect`]: crate::device::DeviceMsg::Disconnect

use futures::FutureExt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use ucr_integration::{DeviceHandle, Wanted};

/// The release gate of one Apple TV, see the module docs. Clones share the gate.
#[derive(Clone)]
pub struct ReleaseGate(Arc<Gate>);

struct Gate {
    /// What the gate has seen of the device. The releases after it are not given out yet.
    seen: Mutex<Wanted>,
    /// For the log lines of the senders.
    device_id: Box<str>,
}

impl ReleaseGate {
    /// A gate for `device`. The releases before this call do not count.
    pub fn new(device: &DeviceHandle) -> Self {
        Self(Arc::new(Gate {
            seen: Mutex::new(device.wanted()),
            device_id: device.id().into(),
        }))
    }

    /// Lock the gate until the returned value is dropped. Do not keep it over an `.await`.
    ///
    /// A panic while the gate is locked leaves its value valid: [`Wanted`] stores what it has
    /// seen in one step. So a poisoned lock is used as it is.
    #[must_use = "the gate is locked only while the value lives"]
    pub fn lock(&self) -> Locked<'_> {
        Locked {
            seen: self.0.seen.lock().unwrap_or_else(PoisonError::into_inner),
            device_id: &self.0.device_id,
        }
    }
}

/// The locked gate, see [`ReleaseGate::lock`]. No other holder can look or send until it is
/// dropped.
pub struct Locked<'a> {
    seen: MutexGuard<'a, Wanted>,
    device_id: &'a str,
}

impl Locked<'_> {
    /// The id of the device.
    pub const fn device_id(&self) -> &str {
        self.device_id
    }

    /// True if the device is wanted now and was released since the gate took the releases as
    /// seen last. The releases so far are then taken as seen, and the caller sends
    /// [`DeviceMsg::StandbyEnded`] before it unlocks the gate:
    /// [`send_standby_ended`] does both. While the device is not wanted, nothing is taken: the use
    /// is read first.
    ///
    /// [`DeviceMsg::StandbyEnded`]: crate::device::DeviceMsg::StandbyEnded
    /// [`send_standby_ended`]: crate::driver::link::send_standby_ended
    #[must_use = "the release is taken: the caller sends `StandbyEnded`"]
    pub fn take_standby_end(&mut self) -> bool {
        self.seen.get() && self.take()
    }

    /// Take the releases so far as seen: they give no [`DeviceMsg::StandbyEnded`] later. For the
    /// link, when it sends [`DeviceMsg::Disconnect`], and at a wake while it has no open
    /// [`DeviceMsg::Connect`].
    ///
    /// [`DeviceMsg::StandbyEnded`]: crate::device::DeviceMsg::StandbyEnded
    /// [`DeviceMsg::Disconnect`]: crate::device::DeviceMsg::Disconnect
    /// [`DeviceMsg::Connect`]: crate::device::DeviceMsg::Connect
    pub fn forget(&mut self) {
        let _ = self.take();
    }

    /// Take the releases so far as seen. True if there was one.
    fn take(&mut self) -> bool {
        matches!(poll_once(self.seen.released()), Some(Ok(())))
    }
}

/// Poll `future` once, without the coop budget of the task: a Tokio future can answer `Pending`
/// when the budget is used up, also when its value is there. [`Wanted`] waits on a Tokio `watch`,
/// which takes part in the budget.
pub fn poll_once<F: Future>(future: F) -> Option<F::Output> {
    tokio::task::unconstrained(future).now_or_never()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config_store::tests::device;
    use crate::test_support::{TestDriver, subscribe, until};
    use crate::util::alloc_count::measure;
    use ucr_integration::entity::{NoCommands, Sensor};
    use ucr_integration_testing::TestRemote;

    /// A driver with one entity of the test device, the device, its gate, a value that reads
    /// whether the device is wanted, and a Remote that uses the device.
    async fn gated() -> (TestDriver, DeviceHandle, ReleaseGate, Wanted, TestRemote) {
        let driver = TestDriver::start().await;
        let cfg = device();
        let device = driver
            .handle()
            .add_device(cfg.key.clone())
            .await
            .expect("add the device");
        let gate = ReleaseGate::new(&device);
        let probe = device.wanted();
        let kind = crate::entities::SensorKind::App;
        let entity = crate::entities::sensor::entity(&cfg, kind);
        device
            .add_entity::<Sensor>(entity, NoCommands)
            .await
            .expect("sensor");
        let mut remote = driver.remote().await;
        let id = crate::entities::EntityKind::Sensor(kind).entity_id(&cfg.key);
        subscribe(&mut remote, &[&id]).await;
        until("the device is wanted", || probe.get()).await;
        (driver, device, gate, probe, remote)
    }

    async fn event(remote: &mut TestRemote, msg: &str) {
        remote.send_event(msg, None).await.expect("send the event");
    }

    async fn stop(driver: TestDriver, remote: TestRemote) {
        remote.close().await;
        driver.stop().await.expect("a clean stop");
    }

    /// A release with its wake is given out once, to the first that looks, also through a clone
    /// of the gate. Without a release nothing is given out.
    #[tokio::test]
    async fn a_release_with_its_wake_is_given_out_once() {
        let (driver, _device, gate, probe, mut remote) = gated().await;
        let other = gate.clone();
        assert!(!gate.lock().take_standby_end(), "no release yet");
        event(&mut remote, "enter_standby").await;
        until("the device is not wanted", || !probe.get()).await;
        event(&mut remote, "exit_standby").await;
        until("the device is wanted again", || probe.get()).await;
        assert!(other.lock().take_standby_end(), "the first look");
        assert!(!gate.lock().take_standby_end(), "the second look");
        assert!(!other.lock().take_standby_end(), "the third look");
        stop(driver, remote).await;
    }

    /// While the device is not wanted, a look takes nothing: the wake that follows finds the
    /// release. A release that was forgotten is not given out.
    #[tokio::test]
    async fn a_release_without_a_wake_stays_in_the_gate() {
        let (driver, _device, gate, probe, mut remote) = gated().await;
        event(&mut remote, "enter_standby").await;
        until("the device is not wanted", || !probe.get()).await;
        assert!(!gate.lock().take_standby_end(), "not wanted");
        event(&mut remote, "exit_standby").await;
        until("the device is wanted again", || probe.get()).await;
        assert!(gate.lock().take_standby_end(), "the release was kept");

        event(&mut remote, "enter_standby").await;
        until("the device is not wanted again", || !probe.get()).await;
        gate.lock().forget();
        event(&mut remote, "exit_standby").await;
        until("the device is wanted once more", || probe.get()).await;
        assert!(!gate.lock().take_standby_end(), "the release was forgotten");
        stop(driver, remote).await;
    }

    /// A gate whose lock is poisoned works after the panic.
    #[tokio::test]
    async fn a_poisoned_gate_is_used_as_it_is() {
        let (driver, _device, gate, probe, mut remote) = gated().await;
        let shared = gate.clone();
        let panicked = std::thread::spawn(move || {
            let _locked = shared.lock();
            panic!("test panic while the gate is locked");
        })
        .join();
        assert!(panicked.is_err());
        assert!(gate.0.seen.is_poisoned());
        event(&mut remote, "enter_standby").await;
        until("the device is not wanted", || !probe.get()).await;
        event(&mut remote, "exit_standby").await;
        until("the device is wanted again", || probe.get()).await;
        assert!(gate.lock().take_standby_end());
        assert!(!gate.lock().take_standby_end());
        stop(driver, remote).await;
    }

    /// A release is found also when the coop budget of the task is used up: a handler runs in a
    /// task of the library that can have used it. Many gates look in one poll of the task, more
    /// than the budget allows.
    #[tokio::test]
    async fn a_release_is_found_with_the_budget_used_up() {
        let (driver, device, _gate, probe, mut remote) = gated().await;
        let gates: Vec<_> = (0..1000).map(|_| ReleaseGate::new(&device)).collect();
        event(&mut remote, "enter_standby").await;
        until("the device is not wanted", || !probe.get()).await;
        event(&mut remote, "exit_standby").await;
        until("the device is wanted again", || probe.get()).await;
        let found = gates
            .iter()
            .filter(|gate| gate.lock().take_standby_end())
            .count();
        assert_eq!(gates.len(), found);
        stop(driver, remote).await;
    }

    /// The look of a command without a release allocates nothing. Each command does it.
    #[tokio::test]
    async fn alloc_look_without_a_release() {
        let (driver, _device, gate, _probe, remote) = gated().await;
        let mut taken = false;
        let ((), allocs) = measure(|| taken |= gate.lock().take_standby_end());
        assert!(!taken);
        assert_eq!(0, allocs.blocks);
        stop(driver, remote).await;
    }
}
