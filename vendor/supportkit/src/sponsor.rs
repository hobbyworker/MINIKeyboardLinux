//! "Buy Me a Coffee": GitHub Sponsors next to Ko-fi's own badge — SupportKitApple's and SupportKitWin's `SponsorSection`.
//! The links open in the browser (the OpenURI portal in a Flatpak).

use adw::prelude::*;

use crate::platform::{self, GITHUB_MARK, KOFI};
use crate::words::SPONSOR;

/// The section: its name over a row with the two buttons. A link that is `None` hides its button. Rows the app adds go under
/// the buttons in the same list — the switch that shows or hides the app's ♥ Sponsor button belongs here
/// (`sponsor_button::row`, 3.0.0).
pub fn section(github_sponsors: Option<&str>, kofi: Option<&str>, language: &str) -> adw::PreferencesGroup {
    platform::ensure_style();
    let buttons = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .halign(gtk::Align::Center)
        .margin_top(12)
        .margin_bottom(12)
        .build();
    // Two badges, not words: they keep their order in every language.
    buttons.set_direction(gtk::TextDirection::Ltr);
    if let Some(link) = github_sponsors {
        buttons.append(&github_button(link));
    }
    if let Some(link) = kofi {
        buttons.append(&kofi_button(link, language));
    }
    // A preferences row, so it sits in the group's list — on its card, with rows the app adds after it (libadwaita 1.7 keeps
    // any other widget out of the list).
    let row = adw::PreferencesRow::builder().activatable(false).selectable(false).child(&buttons).build();
    let group = adw::PreferencesGroup::builder().title(SPONSOR.t("Buy Me a Coffee", language)).build();
    group.add(&row);
    group
}

fn github_button(link: &str) -> gtk::Button {
    let mark = gtk::Image::builder().pixel_size(20).build();
    mark.set_paintable(platform::picture(GITHUB_MARK).as_ref());
    let heart = gtk::Label::builder().label("\u{2665}").css_classes(["supportkit-heart"]).build();
    // GitHub's own word on its button — never translated.
    let word = gtk::Label::builder().label("Sponsor").css_classes(["supportkit-sponsor"]).build();
    let line =
        gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(4).halign(gtk::Align::Center).build();
    line.append(&heart);
    line.append(&word);
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(3)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .build();
    content.append(&mark);
    content.append(&line);
    // GitHub's button as GitHub draws it, the heart before the word, in every language — GTK gives each widget the
    // default direction, not its parent's.
    for part in [&line, &content] {
        part.set_direction(gtk::TextDirection::Ltr);
    }
    let button = gtk::Button::builder()
        .child(&content)
        .css_classes(["supportkit-github"])
        .tooltip_text("GitHub Sponsors")
        .valign(gtk::Align::Center)
        .build();
    // Read out by its name, not the word on the badge — the same as its tooltip.
    button.update_property(&[gtk::accessible::Property::Label("GitHub Sponsors")]);
    let link = link.to_owned();
    button.connect_clicked(move |button| platform::open(button, &link));
    button
}

fn kofi_button(link: &str, language: &str) -> gtk::Button {
    let badge = platform::logo_picture(KOFI);
    badge.set_content_fit(gtk::ContentFit::Contain);
    badge.set_can_shrink(true);
    // The badge's own size is 672 × 356; held to the GitHub button's width, it keeps its shape (98 × 52).
    let badge = adw::Clamp::builder().maximum_size(98).tightening_threshold(98).child(&badge).build();
    badge.set_size_request(98, 52);
    let name = SPONSOR.t("Support me on Ko-fi", language);
    let button = gtk::Button::builder()
        .child(&badge)
        .css_classes(["flat", "supportkit-kofi"])
        .tooltip_text(name.as_str())
        .valign(gtk::Align::Center)
        .build();
    // The badge is a picture alone; without a label a screen reader has nothing to say.
    button.update_property(&[gtk::accessible::Property::Label(&name)]);
    let link = link.to_owned();
    button.connect_clicked(move |button| platform::open(button, &link));
    button
}
