// Copyright (c) 2026 Henrik Widlund
// SPDX-License-Identifier: MPL-2.0

//! The devices that rejected the credentials of the driver, for the setup flow. Pairing again
//! fixes such a device. A device is not marked when another device answers at its address, or
//! when it cannot be reached.
//!
//! The link of a device sets the mark of the device from each status of its actor. The setup
//! reads the marks while it builds a page: without a wait and without I/O. The device manager
//! removes the mark of a removed device, and of a device whose actor or link panicked, see
//! [`crate::panics`].
//!
//! The driver has a second set, [`PasswordMarks`]: the devices whose Apple TV refused the AirPlay
//! password of the device, or the lack of one, in the last MRP connect. Storing the password in
//! the setup fixes such a device. The link sets that mark from each
//! [`DeviceEvent::PasswordNeeded`](crate::device::DeviceEvent::PasswordNeeded) of its actor, and
//! the device manager removes it in the same two cases.
//!
//! The driver has a third set, [`AccessMarks`]: the devices whose Apple TV refused the last MRP
//! connect because it allows only people of its home. A change of `Allow Access` in the AirPlay
//! settings of the Apple TV fixes such a device. The link sets that mark from each
//! [`DeviceEvent::AccessDenied`](crate::device::DeviceEvent::AccessDenied) of its actor, and the
//! device manager removes it in the same two cases.
//!
//! The three sets and their marks have types of their own, so that code that mixes them up does
//! not compile.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The keys of the devices that rejected the credentials. Clones share the keys.
#[derive(Debug, Clone, Default)]
pub struct LostPairings(Arc<Mutex<HashSet<Arc<str>>>>);

impl LostPairings {
    /// Returns `true` if the device with `key` rejected the credentials.
    pub fn contains(&self, key: &str) -> bool {
        self.keys().contains(key)
    }

    /// The mark of the device with `key`, for its link. It starts as not set.
    pub fn mark(&self, key: Arc<str>) -> PairingMark {
        PairingMark {
            key,
            lost: false,
            all: self.clone(),
        }
    }

    /// Remove the mark of a removed device, or of a device whose actor or link panicked. Its
    /// link must not run anymore.
    pub fn remove(&self, key: &str) {
        self.keys().remove(key);
    }

    /// The keys. A writer cannot leave them half changed, so a poisoned lock is used as it is.
    fn keys(&self) -> MutexGuard<'_, HashSet<Arc<str>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The mark of one device in [`LostPairings`].
#[derive(Debug)]
pub struct PairingMark {
    key: Arc<str>,
    /// The value that was set last: the lock is taken only for a change.
    lost: bool,
    all: LostPairings,
}

impl PairingMark {
    /// Set whether the device rejected the credentials.
    pub fn set(&mut self, lost: bool) {
        if lost == self.lost {
            return;
        }
        self.lost = lost;
        if lost {
            self.all.keys().insert(self.key.clone());
        } else {
            self.all.keys().remove(&*self.key);
        }
    }
}

/// The keys of the devices that need an AirPlay password. Clones share the keys. The set works
/// as [`LostPairings`] does.
#[derive(Debug, Clone, Default)]
pub struct PasswordMarks(LostPairings);

impl PasswordMarks {
    /// Returns `true` if the device with `key` needs an AirPlay password.
    pub fn contains(&self, key: &str) -> bool {
        self.0.contains(key)
    }

    /// The mark of the device with `key`, for its link. It starts as not set.
    pub fn mark(&self, key: Arc<str>) -> PasswordMark {
        PasswordMark(self.0.mark(key))
    }

    /// Remove the mark of a removed device, or of a device whose actor or link panicked. Its
    /// link must not run anymore.
    pub fn remove(&self, key: &str) {
        self.0.remove(key);
    }
}

/// The mark of one device in [`PasswordMarks`].
#[derive(Debug)]
pub struct PasswordMark(PairingMark);

impl PasswordMark {
    /// Set whether the device needs an AirPlay password.
    pub fn set(&mut self, needed: bool) {
        self.0.set(needed);
    }
}

/// The keys of the devices whose Apple TV allows only people of its home. Clones share the keys.
/// The set works as [`LostPairings`] does.
#[derive(Debug, Clone, Default)]
pub struct AccessMarks(LostPairings);

impl AccessMarks {
    /// Returns `true` if the Apple TV of the device with `key` allows only people of its home.
    pub fn contains(&self, key: &str) -> bool {
        self.0.contains(key)
    }

    /// The mark of the device with `key`, for its link. It starts as not set.
    pub fn mark(&self, key: Arc<str>) -> AccessMark {
        AccessMark(self.0.mark(key))
    }

    /// Remove the mark of a removed device, or of a device whose actor or link panicked. Its
    /// link must not run anymore.
    pub fn remove(&self, key: &str) {
        self.0.remove(key);
    }
}

/// The mark of one device in [`AccessMarks`].
#[derive(Debug)]
pub struct AccessMark(PairingMark);

impl AccessMark {
    /// Set whether the Apple TV of the device allows only people of its home.
    pub fn set(&mut self, denied: bool) {
        self.0.set(denied);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_access_mark_sets_only_its_own_device() {
        let denied = AccessMarks::default();
        let mut tv = denied.mark("tv".into());
        let mut den = denied.mark("den".into());
        assert!(!denied.contains("tv"));

        tv.set(true);
        den.set(true);
        tv.set(false);
        assert!(!denied.contains("tv"));
        assert!(denied.contains("den"));

        denied.remove("den");
        assert!(!denied.contains("den"));
    }

    #[test]
    fn a_password_mark_sets_only_its_own_device() {
        let needed = PasswordMarks::default();
        let mut tv = needed.mark("tv".into());
        let mut den = needed.mark("den".into());
        assert!(!needed.contains("tv"));

        tv.set(true);
        den.set(true);
        tv.set(false);
        assert!(!needed.contains("tv"));
        assert!(needed.contains("den"));

        needed.remove("den");
        assert!(!needed.contains("den"));
    }

    #[test]
    fn a_mark_sets_only_its_own_device() {
        let lost = LostPairings::default();
        let mut tv = lost.mark("tv".into());
        let mut den = lost.mark("den".into());
        assert!(!lost.contains("tv"));

        tv.set(true);
        tv.set(true);
        assert!(lost.contains("tv"));
        assert!(!lost.contains("den"));
        assert!(!lost.contains("unknown"));

        den.set(true);
        tv.set(false);
        assert!(!lost.contains("tv"));
        assert!(lost.contains("den"));
    }

    #[test]
    fn remove_removes_the_mark_of_a_removed_device() {
        let lost = LostPairings::default();
        lost.mark("tv".into()).set(true);
        lost.remove("tv");
        assert!(!lost.contains("tv"));
        // A key without a mark changes nothing.
        lost.remove("unknown");
        // A new device with the same key starts as not set, and its mark can be set.
        let mut mark = lost.mark("tv".into());
        assert!(!lost.contains("tv"));
        mark.set(true);
        assert!(lost.contains("tv"));
    }
}
