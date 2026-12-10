//! Preferences ▸ Sponsor, in a build with the `sponsor` feature — the app's own builds. The page is the macOS app's
//! Sponsor pane: the line on top, Buy Me a Coffee with the switch "Show Sponsor button" on its card, and Share — and a ♥
//! between Save and the menu opens it, which that switch hides (the user, 2026-12-10; the other editions do the same).
//! The sections and the switch are SupportKit for GTK's (`vendor/supportkit`, 3.0.0); the words here are the app's own. A
//! build without the feature has none of it, and nothing of the kit.

/// The page's name, to open Preferences on it.
pub(crate) const PAGE: &str = "sponsor";

#[cfg(feature = "sponsor")]
pub(crate) use with_kit::Sponsor;
#[cfg(not(feature = "sponsor"))]
pub(crate) use without_kit::Sponsor;

#[cfg(feature = "sponsor")]
mod with_kit {
    use std::path::Path;
    use std::rc::Rc;

    use adw::prelude::*;
    use supportkit::share::{self, ShareOptions};
    use supportkit::sponsor_button::{self, SponsorButtonSettings};
    use supportkit::{JsonFileSettings, SupportSettings, language, sponsor};

    use super::PAGE;
    use crate::i18n::{fill, t};
    use crate::settings::LANGUAGES;
    use crate::{AppInfo, SponsorLinks};

    /// The user's own share message — the other editions' key; nothing is kept while it is the default.
    const SHARE_MESSAGE_KEY: &str = "share.customMessage";

    /// What the page and the ♥ need: the links, where the switch and the share message are kept, the interface's
    /// language, and the ♥ itself.
    pub(crate) struct Sponsor {
        name: String,
        links: SponsorLinks,
        settings: Rc<dyn SupportSettings>,
        /// One of the kit's languages — the interface's.
        language: &'static str,
        heart: gtk::Button,
    }

    impl std::fmt::Debug for Sponsor {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.debug_struct("Sponsor").field("language", &self.language).finish_non_exhaustive()
        }
    }

    impl Sponsor {
        /// In a build that gives the links; `path` is where the page keeps its values (a file of its own). After the
        /// language is set up, and once GTK is — the ♥ is made here.
        pub(crate) fn new(info: &AppInfo, path: &Path) -> Option<Rc<Self>> {
            let links = info.sponsor.clone()?;
            // The language gettext shows — the one chosen in Preferences is in `LANGUAGE` by now (`prepare`).
            let spoken: Vec<&str> = LANGUAGES.iter().map(|(code, _)| *code).filter(|code| *code != "en").collect();
            let language = language::from_environment(&spoken);
            let settings: Rc<dyn SupportSettings> = Rc::new(JsonFileSettings::load(path));
            // The ♥ between Save and the menu: Preferences on this page. Shown unless "Show Sponsor button" is off.
            let heart = gtk::Button::builder()
                .icon_name("emote-love-symbolic")
                .tooltip_text(t("Sponsor"))
                .action_name("win.sponsor")
                .visible(sponsor_button::is_shown(&SponsorButtonSettings::default(), &*settings))
                .build();
            heart.add_css_class("sponsor-heart");
            Some(Rc::new(Self { name: info.name.clone(), links, settings, language, heart }))
        }

        /// The ♥ — for the header, between Save and the menu.
        pub(crate) fn button(&self) -> gtk::Button {
            self.heart.clone()
        }

        /// The line on top of the page.
        fn intro(&self) -> String {
            fill(&t("%@ is free. If it's been helpful, your support means a lot."), &[&self.name])
        }

        /// Preferences ▸ Sponsor.
        pub(crate) fn page(&self) -> adw::PreferencesPage {
            let page =
                adw::PreferencesPage::builder().name(PAGE).title(t("Sponsor")).icon_name("emote-love-symbolic").build();
            // The macOS pane's line: a heart, and the app's words — in Arabic read right to left from the app's Latin name.
            let heart = gtk::Image::builder().icon_name("emote-love-symbolic").valign(gtk::Align::Start).build();
            heart.add_css_class("sponsor-heart");
            let line = gtk::Label::builder()
                .label(language::directed(&self.intro(), self.language))
                .wrap(true)
                .xalign(0.0)
                .hexpand(true)
                .build();
            let top = gtk::Box::builder().spacing(10).build();
            top.append(&heart);
            top.append(&line);
            let intro = adw::PreferencesGroup::new();
            intro.add(&top);
            page.add(&intro);

            let coffee = sponsor::section(Some(&self.links.github_sponsors), Some(&self.links.kofi), self.language);
            // "Show Sponsor button": flipping it shows or hides the ♥ at once.
            let row = sponsor_button::row(
                &self.name,
                self.settings.clone(),
                &SponsorButtonSettings::default(),
                self.language,
            );
            let heart = self.heart.clone();
            row.connect_active_notify(move |row| heart.set_visible(row.is_active()));
            coffee.add(&row);
            page.add(&coffee);

            let message = fill(&t("%@ — set the keys, knobs and lighting of small USB macro keyboards"), &[&self.name]);
            let link = shared_page(&self.links.site, self.language);
            page.add(&share::section(
                &ShareOptions {
                    default_message: &message,
                    link: Some(&link),
                    // The name is the same in every language — one tag.
                    hashtags: &[self.name.as_str()],
                    message_key: SHARE_MESSAGE_KEY,
                },
                self.settings.clone(),
                self.language,
            ));
            page
        }
    }

    /// The site's page in `language`, as Share sends it and the other editions do: the address alone in English, then
    /// `/<language>/` by the site's keys — lower case, and Portugal's Portuguese is `pt`.
    fn shared_page(site: &str, language: &str) -> String {
        match language {
            "en" => site.to_owned(),
            "pt-PT" => format!("{site}/pt/"),
            code => format!("{site}/{}/", code.to_ascii_lowercase()),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::shared_page;

        #[test]
        fn share_sends_the_site_in_the_interface_s_language() {
            let site = "https://example.com";
            assert_eq!(shared_page(site, "en"), "https://example.com");
            assert_eq!(shared_page(site, "ko"), "https://example.com/ko/");
            assert_eq!(shared_page(site, "pt-BR"), "https://example.com/pt-br/");
            assert_eq!(shared_page(site, "pt-PT"), "https://example.com/pt/");
            assert_eq!(shared_page(site, "zh-Hant"), "https://example.com/zh-hant/");
            assert_eq!(shared_page(site, "es-419"), "https://example.com/es-419/");
        }
    }
}

/// Without the feature there is no sponsor — never one to make, so its calls are never made.
#[cfg(not(feature = "sponsor"))]
mod without_kit {
    use std::path::Path;
    use std::rc::Rc;

    use crate::AppInfo;

    #[derive(Debug)]
    pub(crate) enum Sponsor {}

    impl Sponsor {
        pub(crate) fn new(_: &AppInfo, _: &Path) -> Option<Rc<Self>> {
            None
        }

        pub(crate) fn page(&self) -> adw::PreferencesPage {
            match *self {}
        }

        pub(crate) fn button(&self) -> gtk::Button {
            match *self {}
        }
    }
}
