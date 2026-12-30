// Copyright (c) 2026 Henrik Widlund
// Copyright (c) 2023 Unfolded Circle ApS, Markus Zehnder <markus.z@unfoldedcircle.com>
// SPDX-License-Identifier: MPL-2.0

//! The own pages of the setup flow. The field ids are what the flow reads from the answers.

use super::Found;
use crate::config_store::{DeviceConfig, SiriMode};
use strum::VariantArray;
use ucr_integration::setup::{Field, Form};

/// The id of the AirPlay password field, on the password page and on the options page of a
/// configured device.
pub const PASSWORD: &str = "airplay_password";

/// The text of the PIN page for an Apple TV that shows no PIN.
const NO_PIN: &str = "If the Apple TV shows no PIN, \"Require Password\" is on in its AirPlay \
                      settings. Start the setup again, or turn the setting off for the pairing.";

/// The text of the options page of a device that needs an AirPlay password.
const PASSWORD_ASKED: &str = "The Apple TV asks for an AirPlay password.";

/// The text of the options page of a device whose Apple TV allows only people of its home.
const HOME_ONLY: &str = "The Apple TV allows only people of its home. Change \"Allow Access\" in \
                         its AirPlay settings to get media info, volume and outputs.";

/// The PIN that the Apple TV `name` shows. A text field keeps a leading zero. The text below it
/// is for an Apple TV that requires an AirPlay password and did not announce it in the search:
/// it shows no PIN.
pub fn pin(name: &str) -> Form {
    Form::new("Enter the PIN")
        .field(Field::text("pin", format!("Enter the PIN shown on {name}")).pattern("^[0-9]{4}$"))
        .field(note(NO_PIN))
}

/// The AirPlay password of the Apple TV `name`, in place of the PIN page for an Apple TV that
/// announces that it requires one. The field has no pattern, because the flow checks the length
/// in characters, and no value.
pub fn password(name: &str) -> Form {
    Form::new("AirPlay password").field(Field::password(
        PASSWORD,
        format!("Enter the AirPlay password of {name}"),
    ))
}

/// A text line of a page.
fn note(text: &str) -> Field {
    Field::label("info", "Note", text)
}

/// The options of a new Apple TV after the pairing. The address, the Siri protocol and the
/// play/pause option only in the advanced setup (`expert`).
pub fn device(cfg: &DeviceConfig, expert: bool) -> Form {
    options(Form::new("Apple TV settings"), cfg, expert)
}

/// The options of a configured device, and the Apple TVs on the network it can be linked to.
/// The list has an item that keeps the identifiers only when the device itself is not found.
/// Without an Apple TV that can be linked, the page has no list. The address, the Siri protocol
/// and the play/pause option only in the advanced setup (`expert`).
///
/// The page has the AirPlay password field, without a pattern and without a value, when the
/// Apple TV of the device is in `found` and announces that it requires a password, when the
/// device needs an AirPlay password (`marked`), or when the device has a stored password. For a
/// marked device, a text above the field says that the Apple TV asks for the password.
///
/// For a device whose Apple TV allows only people of its home (`home_only`), the first field of
/// the page is a text that names the setting. A device that is also `marked` has only the text
/// of the password: the page has one text for a mark.
pub fn configure(
    cfg: &DeviceConfig,
    found: &[Found],
    expert: bool,
    marked: bool,
    home_only: bool,
) -> Form {
    let form = Form::new(format!("Configure {}", cfg.name));
    let form = if home_only && !marked {
        form.field(note(HOME_ONLY))
    } else {
        form
    };
    let current = found.iter().find(|f| cfg.matches_any(f.ids()));
    let form = if found.is_empty() {
        form
    } else {
        let keep = current
            .is_none()
            .then(|| ("", "Not in the list: no change".to_owned()));
        let items = found
            .iter()
            .map(|f| (f.id.as_str(), format!("{} ({})", device_label(f), f.id)))
            .chain(keep);
        let selected = current.map_or("", |f| f.id.as_str());
        form.field(Field::dropdown("device", "Apple TV on the network", items).selected(selected))
    };
    let announced = current.is_some_and(|f| f.password_required);
    let form = if marked || announced || cfg.airplay_password.is_some() {
        let form = if marked {
            form.field(note(PASSWORD_ASKED))
        } else {
            form
        };
        form.field(Field::password(PASSWORD, "AirPlay password"))
    } else {
        form
    };
    options(form, cfg, expert)
}

/// `form` with the options of `cfg`: the address, the Siri protocol and the play/pause option
/// only when `expert` is set. A page without them keeps the Siri mode and the play/pause option;
/// the address follows the address rule of the setup.
fn options(form: Form, cfg: &DeviceConfig, expert: bool) -> Form {
    if expert {
        form.field(address(cfg))
            .field(global_volume(cfg.global_volume))
            .field(siri_mode(cfg.siri_mode))
            .field(play_pause_key(cfg.play_pause_key))
    } else {
        form.field(global_volume(cfg.global_volume))
    }
}

/// The address field with the address that the user entered for the device.
fn address(cfg: &DeviceConfig) -> Field {
    let address = match cfg.address {
        Some(a) if cfg.manual_address => a.to_string(),
        _ => String::new(),
    };
    Field::text("address", "IP address (leave empty to search the network)")
        .value(address)
        .into()
}

fn siri_mode(value: SiriMode) -> Field {
    let items = SiriMode::VARIANTS
        .iter()
        .map(|&m| (<&str>::from(m), m.label()));
    Field::dropdown(
        "siri_mode",
        "Siri protocol (change only to find errors)",
        items,
    )
    .selected(<&str>::from(value))
    .into()
}

fn play_pause_key(value: bool) -> Field {
    Field::checkbox(
        "play_pause_key",
        "When nothing plays, play/pause goes to the app on the screen",
        value,
    )
}

fn global_volume(value: bool) -> Field {
    Field::checkbox(
        "global_volume",
        "Change volume on all connected devices",
        value,
    )
}

/// The name of a found Apple TV with its address, as the choice page shows it.
pub fn device_label(f: &Found) -> String {
    f.address
        .map_or_else(|| f.name.clone(), |a| format!("{} ({a})", f.name))
}
