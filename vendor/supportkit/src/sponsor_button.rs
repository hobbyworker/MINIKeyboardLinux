//! "Show Sponsor button": the user's choice whether the app's ♥ Sponsor button — the one that opens its sponsor page —
//! shows. Offering the choice is the app's call (3.0.0): an app that does puts the switch's row in its sponsor section
//! (`sponsor::section(…).add(&sponsor_button::row(…))`) and reads the value where it lays the button out
//! ([`is_shown`]) — shown, the button goes where it is easy to see; hidden, the app leaves it out. Sponsoring stays on the
//! sponsor page either way. An app that always shows its button doesn't use any of this. The same as SupportKitApple's
//! `SponsorButton` and SupportKitWin's.

use std::rc::Rc;

use adw::prelude::*;

use crate::settings::SupportSettings;
use crate::words::SPONSOR_BUTTON;

/// Where the choice is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SponsorButtonSettings {
    /// The switch in [`row`]. Missing means shown.
    pub shown_key: String,
}

impl Default for SponsorButtonSettings {
    fn default() -> Self {
        Self { shown_key: "sponsor.buttonShown".to_owned() }
    }
}

/// Whether the user wants the ♥ Sponsor button shown — yes until they turn it off.
pub fn is_shown(button: &SponsorButtonSettings, settings: &dyn SupportSettings) -> bool {
    settings.bool(&button.shown_key).unwrap_or(true)
}

/// "Show Sponsor button" with a line under it — an `adw::SwitchRow` for the sponsor section, under Buy Me a Coffee's
/// buttons: `sponsor::section(…).add(&sponsor_button::row(…))`. The choice is kept as the user flips it; an app that shows
/// or hides its button at once connects to the row's `active` itself.
pub fn row(
    app_name: &str,
    settings: Rc<dyn SupportSettings>,
    button: &SponsorButtonSettings,
    language: &str,
) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder()
        .title(SPONSOR_BUTTON.t("Show Sponsor button", language))
        .subtitle(SPONSOR_BUTTON.format(
            "Turn this off to hide the ♥ Sponsor button in %@. You can sponsor from this screen at any time.",
            language,
            &[app_name],
        ))
        .subtitle_lines(0)
        .active(is_shown(button, &*settings))
        .build();
    let key = button.shown_key.clone();
    row.connect_active_notify(move |row| settings.set_bool(&key, row.is_active()));
    row
}

/// The row in a group of its own, with no title — for an app with no sponsor section to put it in.
pub fn section(
    app_name: &str,
    settings: Rc<dyn SupportSettings>,
    button: &SponsorButtonSettings,
    language: &str,
) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.add(&row(app_name, settings, button, language));
    group
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::MemorySettings;

    fn keys() -> SponsorButtonSettings {
        SponsorButtonSettings { shown_key: "shown".to_owned() }
    }

    #[test]
    fn the_kits_key() {
        assert_eq!(SponsorButtonSettings::default().shown_key, "sponsor.buttonShown");
    }

    /// Nothing kept means shown; off is hidden.
    #[test]
    fn the_button_starts_shown() {
        let store = MemorySettings::new();
        assert!(is_shown(&keys(), &store));
        store.set_bool("shown", false);
        assert!(!is_shown(&keys(), &store));
        store.set_bool("shown", true);
        assert!(is_shown(&keys(), &store));
    }

    /// Reading the choice writes nothing.
    #[test]
    fn reading_the_choice_writes_nothing() {
        let store = MemorySettings::new();
        assert!(is_shown(&keys(), &store));
        assert!(store.is_empty());
    }
}
