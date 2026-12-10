//! "Share": X · Threads · Copy, and the message they send, which the user can rewrite. The app brings the default message,
//! the link, its hashtags and where to keep the user's own message; every other word is this section's. Copy says it copied
//! with a toast. SupportKitApple's and SupportKitWin's `ShareSection`, the same rules — and their plain values first, so
//! they can be tested without a window.

use std::rc::Rc;

use adw::prelude::*;

use crate::platform::{self, THREADS, X};
use crate::settings::SupportSettings;
use crate::words::SHARE;

/// Where each share button sends the message.
pub mod links {
    use super::hashtags;

    /// The message and the link as one line — what Threads and the clipboard get. The link goes as the app gave it.
    pub fn line(text: &str, link: Option<&str>) -> String {
        match link {
            Some(link) => format!("{text} {link}"),
            None => text.to_owned(),
        }
    }

    /// X takes the message, the link and the hashtags as parameters of their own.
    pub fn x(text: &str, link: Option<&str>, hashtags: &[&str]) -> String {
        let mut query = format!("text={}", escaped(text));
        if let Some(link) = link {
            query.push_str(&format!("&url={}", escaped(link)));
        }
        let tags = hashtags::normalized(hashtags);
        if !tags.is_empty() {
            query.push_str(&format!("&hashtags={}", escaped(&tags.join(","))));
        }
        format!("https://x.com/intent/post?{query}")
    }

    /// Threads takes one text: the message, the link, then the hashtags.
    pub fn threads(text: &str, link: Option<&str>, hashtags: &[&str]) -> String {
        let tags = hashtags::line(hashtags);
        let post = if tags.is_empty() { line(text, link) } else { format!("{} {tags}", line(text, link)) };
        format!("https://www.threads.net/intent/post?text={}", escaped(&post))
    }

    /// A query value: every byte but the unreserved letters, digits and `-._~` percent-encoded — `&`, `=`, `+`, `?` and `#`
    /// in the message would otherwise end or change the parameter it sits in.
    pub(crate) fn escaped(text: &str) -> String {
        let mut out = String::with_capacity(text.len() * 3);
        for byte in text.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                out.push(char::from(byte));
            } else {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
        out
    }
}

/// The hashtags an app adds to posts on X and Threads. Copy leaves them out — what is pasted into a chat has no use for them.
pub mod hashtags {
    /// Each tag as X takes it: no `#`, no spaces or commas, no empties, each once (whatever its case).
    pub fn normalized(tags: &[&str]) -> Vec<String> {
        let mut seen: Vec<String> = Vec::new();
        let mut result = Vec::new();
        for tag in tags {
            let bare: String =
                tag.trim_start_matches('#').chars().filter(|c| !c.is_whitespace() && *c != ',').collect();
            let folded = bare.to_lowercase();
            if !bare.is_empty() && !seen.contains(&folded) {
                seen.push(folded);
                result.push(bare);
            }
        }
        result
    }

    /// The tags as they read in a post: `#MyApp #WindowManager`.
    pub fn line(tags: &[&str]) -> String {
        normalized(tags).iter().map(|tag| format!("#{tag}")).collect::<Vec<_>>().join(" ")
    }
}

/// The editable message: what it starts as, and what gets kept.
pub mod message {
    /// What the editor shows: the user's own message, or the default.
    pub fn initial(stored: Option<&str>, default: &str) -> String {
        match stored {
            Some(stored) if !stored.is_empty() => stored.to_owned(),
            _ => default.to_owned(),
        }
    }

    /// What to keep for a draft: nothing for the default, so a later change of the default reaches everyone who never
    /// edited it — `None` removes the key.
    pub fn stored(draft: &str, default: &str) -> Option<String> {
        (draft != default).then(|| draft.to_owned())
    }

    /// What gets shared: a blank draft falls back to the default.
    pub fn shared(draft: &str, default: &str) -> String {
        if draft.trim().is_empty() { default.to_owned() } else { draft.trim().to_owned() }
    }
}

/// The notes under the message editor: the link the message goes with, and the tags X and Threads add. In a language
/// written right to left the link and the tags sit in the sentence as left-to-right isolates (LRI … PDI) — bare, the link's
/// last `/` and a tag's `#` follow the sentence's direction and land on the other side (`(/https://…/ar)`, `MINIKeyboard#`).
/// Other languages get them bare. On screen only: what the buttons share carries no marks.
pub mod notes {
    use crate::language;
    use crate::words::SHARE;

    /// "This message is shared together with the link (…)."
    pub fn link(link: &str, language: &str) -> String {
        SHARE.format("This message is shared together with the link (%@).", language, &[&left_to_right(link, language)])
    }

    /// "Posts on X and Threads are also tagged …." — `None` when there are no tags.
    pub fn tags(tags: &[&str], language: &str) -> Option<String> {
        let line = super::hashtags::line(tags);
        (!line.is_empty()).then(|| {
            SHARE.format("Posts on X and Threads are also tagged %@.", language, &[&left_to_right(&line, language)])
        })
    }

    /// `text` as a left-to-right isolate in a right-to-left language; as it is in the others.
    pub fn left_to_right(text: &str, language: &str) -> String {
        if language::is_right_to_left(language::matched(language)) {
            format!("\u{2066}{text}\u{2069}")
        } else {
            text.to_owned()
        }
    }

    /// Where a note's isolate (`left_to_right`) sits, with the brackets that hold it — byte offsets, for the label that keeps
    /// it whole. `None` in a note without one: in a language written left to right.
    pub(crate) fn unit(note: &str) -> Option<std::ops::Range<usize>> {
        let start = note.find('\u{2066}')?;
        let end = start + note[start..].find('\u{2069}')? + '\u{2069}'.len_utf8();
        let start = note[..start].strip_suffix(['(', '\u{FF08}']).map_or(start, str::len);
        let end = note[end..].strip_prefix([')', '\u{FF09}']).map_or(end, |rest| note.len() - rest.len());
        Some(start..end)
    }
}

/// What the app hands the section.
#[derive(Clone, Copy, Debug)]
pub struct ShareOptions<'a> {
    /// The message before the user edits it, already in the app's language.
    pub default_message: &'a str,
    /// Shared along with the message. `None` sends the message alone and leaves out the note under it.
    pub link: Option<&'a str>,
    /// Added to posts on X and Threads, with or without `#` — the same in every language, so not part of the message the
    /// user rewrites. None adds none.
    pub hashtags: &'a [&'a str],
    /// The key for the user's own message. Nothing is kept while the message is the default, so a later default reaches
    /// users who never edited it.
    pub message_key: &'a str,
}

/// The section: its name over a row with the share buttons, the message with its Default, and the notes under it.
pub fn section(options: &ShareOptions, settings: Rc<dyn SupportSettings>, language: &str) -> adw::PreferencesGroup {
    platform::ensure_style();
    // In Arabic the message reads right to left from its first word, the app's Latin name too (2.5.1).
    let default = crate::language::directed(options.default_message, language);
    let link = options.link.map(str::to_owned);
    let tags: Vec<String> = options.hashtags.iter().map(|tag| (*tag).to_owned()).collect();
    let key = options.message_key.to_owned();

    let buffer = gtk::TextBuffer::new(None);
    buffer.set_text(&message::initial(settings.string(&key).as_deref(), &default));
    {
        let (settings, default, key) = (settings.clone(), default.clone(), key.clone());
        buffer.connect_changed(move |buffer| match message::stored(&text(buffer), &default) {
            Some(own) => settings.set_string(&key, &own),
            None => settings.remove(&key),
        });
    }
    let shared = {
        let (buffer, default) = (buffer.clone(), default.clone());
        move || message::shared(&text(&buffer), &default)
    };

    let x = share_button("X", Some(X), None, false);
    let threads = share_button("Threads", Some(THREADS), None, true);
    let copy = share_button(&SHARE.t("Copy", language), None, Some("edit-copy-symbolic"), true);
    {
        let (shared, link, tags) = (shared.clone(), link.clone(), tags.clone());
        x.connect_clicked(move |button| {
            platform::open(button, &links::x(&shared(), link.as_deref(), &tag_refs(&tags)));
        });
    }
    {
        let (shared, link, tags) = (shared.clone(), link.clone(), tags.clone());
        threads.connect_clicked(move |button| {
            platform::open(button, &links::threads(&shared(), link.as_deref(), &tag_refs(&tags)));
        });
    }
    {
        let (link, copied) = (link.clone(), SHARE.t("Copied to clipboard", language));
        copy.connect_clicked(move |button| {
            platform::copy(button, &links::line(&shared(), link.as_deref()));
            // The clipboard shows nothing by itself: say that it happened.
            platform::toast(button, &copied);
        });
    }
    let buttons = gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(10).homogeneous(true).build();
    // The brands' order, the same in every language.
    buttons.set_direction(gtk::TextDirection::Ltr);
    buttons.append(&x);
    buttons.append(&threads);
    buttons.append(&copy);

    let title = SHARE.t("Share Message", language);
    let heading = gtk::Box::builder().orientation(gtk::Orientation::Horizontal).build();
    heading.append(
        &gtk::Label::builder().label(title.as_str()).css_classes(["caption-heading"]).hexpand(true).xalign(0.0).build(),
    );
    let reset = gtk::Button::builder().label(SHARE.t("Default", language)).css_classes(["flat", "caption"]).build();
    {
        let (buffer, default) = (buffer.clone(), default.clone());
        reset.connect_clicked(move |_| buffer.set_text(&default));
    }
    heading.append(&reset);

    let editor = gtk::TextView::builder()
        .buffer(&buffer)
        .wrap_mode(gtk::WrapMode::WordChar)
        .accepts_tab(false)
        .top_margin(8)
        .bottom_margin(8)
        .left_margin(8)
        .right_margin(8)
        .height_request(64)
        .build();
    editor.update_property(&[gtk::accessible::Property::Label(&title)]);
    let frame = gtk::Frame::builder().child(&editor).build();

    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .build();
    content.append(&buttons);
    content.append(&heading);
    content.append(&frame);
    // In Arabic the link and the tags read left to right inside the sentence (notes), and stay whole (note).
    if let Some(link) = &link {
        content.append(&note(&notes::link(link, language)));
    }
    if let Some(tags) = notes::tags(&tag_refs(&tags), language) {
        content.append(&note(&tags));
    }
    let row = adw::PreferencesRow::builder().activatable(false).selectable(false).child(&content).build();
    let group = adw::PreferencesGroup::builder().title(SHARE.t("Share", language)).build();
    group.add(&row);
    group
}

fn text(buffer: &gtk::TextBuffer) -> String {
    buffer.text(&buffer.start_iter(), &buffer.end_iter(), false).to_string()
}

fn tag_refs(tags: &[String]) -> Vec<&str> {
    tags.iter().map(String::as_str).collect()
}

/// A share button: the brand's mark, or an icon, and its name — X shows its mark alone. Brand names stay as they are in
/// every language.
fn share_button(label: &str, logo: Option<platform::Logo>, icon: Option<&str>, shows_label: bool) -> gtk::Button {
    let content =
        gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(6).halign(gtk::Align::Center).build();
    if let Some(logo) = logo {
        content.append(&platform::logo_image(logo, 14));
    } else if let Some(icon) = icon {
        content.append(&gtk::Image::from_icon_name(icon));
    }
    if shows_label {
        content.append(&gtk::Label::new(Some(label)));
    }
    let button = gtk::Button::builder().child(&content).tooltip_text(label).build();
    // X shows its mark alone; without a label a screen reader has nothing to say.
    button.update_property(&[gtk::accessible::Property::Label(label)]);
    button
}

/// A note under the message: small, dimmed, wrapped, and selectable — the link can be copied from it.
///
/// In a language written right to left the link or the tags stay whole with their brackets: a narrow line breaks before
/// them, not inside. Broken, each half was laid out on its own line and they landed at the lines' far ends (2.6.1). Other
/// languages wrap as before.
fn note(text: &str) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .css_classes(["caption", "dim-label"])
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .xalign(0.0)
        .selectable(true)
        .build();
    if let Some(unit) = notes::unit(text) {
        let mut whole = gtk::pango::AttrInt::new_allow_breaks(false);
        whole.set_start_index(u32::try_from(unit.start).unwrap_or(0));
        whole.set_end_index(u32::try_from(unit.end).unwrap_or(u32::MAX));
        let attributes = gtk::pango::AttrList::new();
        attributes.insert(whole);
        label.set_attributes(Some(&attributes));
    }
    label
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The message and the link as one line, for Threads and Copy; the link as the app gave it.
    #[test]
    fn the_message_and_the_link_go_as_one_line() {
        assert_eq!(links::line("Hi", Some("https://example.com")), "Hi https://example.com");
        assert_eq!(links::line("Hi", None), "Hi");
        assert_eq!(links::line("Hi", Some("https://example.com/ko/")), "Hi https://example.com/ko/");
    }

    /// X takes the message, the link and the hashtags as parameters of their own; what would break the query is escaped.
    #[test]
    fn x_takes_each_part_as_a_parameter() {
        assert_eq!(
            links::x("A & B = C?", Some("https://example.com"), &["#MyApp", "Window Manager"]),
            "https://x.com/intent/post?text=A%20%26%20B%20%3D%20C%3F&url=https%3A%2F%2Fexample.com&hashtags=MyApp%2CWindowManager"
        );
        assert_eq!(links::x("Hi", None, &[]), "https://x.com/intent/post?text=Hi");
        assert_eq!(links::x("안녕", None, &[]), "https://x.com/intent/post?text=%EC%95%88%EB%85%95");
    }

    /// Threads takes one text: the message, the link, then the hashtags.
    #[test]
    fn threads_takes_one_text() {
        assert_eq!(
            links::threads("Hi", Some("https://example.com"), &["MyApp"]),
            "https://www.threads.net/intent/post?text=Hi%20https%3A%2F%2Fexample.com%20%23MyApp"
        );
        assert_eq!(links::threads("Hi #1", None, &[]), "https://www.threads.net/intent/post?text=Hi%20%231");
    }

    /// `#`, spaces and commas go, and tags that differ only in case are one.
    #[test]
    fn hashtags_are_normalized() {
        assert_eq!(
            hashtags::normalized(&["#MyApp", "myapp", "Window Manager", "", "#", "a,b", "마이앱"]),
            ["MyApp", "WindowManager", "ab", "마이앱"]
        );
        assert_eq!(hashtags::line(&["MyApp", "#마이앱"]), "#MyApp #마이앱");
        assert_eq!(hashtags::line(&[]), "");
    }

    /// The default message is kept as nothing, so a later default reaches those who never edited it; a blank one shares the
    /// default.
    #[test]
    fn the_default_message_is_kept_as_nothing() {
        assert_eq!(message::initial(None, "Default"), "Default");
        assert_eq!(message::initial(Some(""), "Default"), "Default");
        assert_eq!(message::initial(Some("Mine"), "Default"), "Mine");
        assert_eq!(message::stored("Default", "Default"), None);
        assert_eq!(message::stored("Mine", "Default").as_deref(), Some("Mine"));
        assert_eq!(message::stored("", "Default").as_deref(), Some(""));
        assert_eq!(message::shared("  ", "Default"), "Default");
        assert_eq!(message::shared(" Mine ", "Default"), "Mine");
    }

    /// In a language written right to left (Arabic) the link and the tags are LRI … PDI isolates; in the others, bare.
    #[test]
    fn in_arabic_the_link_and_the_tags_read_left_to_right() {
        let link = "https://mini-kb.hobbyworker.me/ar/";
        let arabic = notes::link(link, "ar");
        assert!(arabic.contains(&format!("\u{2066}{link}\u{2069}")), "{arabic}");
        assert!(!notes::link(link, "ko").contains('\u{2066}'));
        assert_eq!(
            notes::link("https://example.com", "en"),
            "This message is shared together with the link (https://example.com)."
        );
        let tags = notes::tags(&["MINIKeyboard"], "ar").unwrap_or_default();
        assert!(tags.contains("\u{2066}#MINIKeyboard\u{2069}"), "{tags}");
        assert_eq!(notes::tags(&[], "ar"), None);
        assert_eq!(
            notes::tags(&["MyApp", "마이앱"], "en").as_deref(),
            Some("Posts on X and Threads are also tagged #MyApp #마이앱.")
        );
    }

    /// A label keeps the isolate whole with the brackets that hold it; a note without one (left to right) has none to keep.
    #[test]
    fn a_notes_unit_is_its_isolate_with_its_brackets() {
        let link = "https://mini-kb.hobbyworker.me/ar/";
        let arabic = notes::link(link, "ar");
        assert_eq!(notes::unit(&arabic).map(|unit| &arabic[unit]), Some(format!("(\u{2066}{link}\u{2069})").as_str()));
        let tags = notes::tags(&["MINIKeyboard"], "ar").unwrap_or_default();
        assert_eq!(notes::unit(&tags).map(|unit| &tags[unit]), Some("\u{2066}#MINIKeyboard\u{2069}"));
        assert_eq!(notes::unit(&notes::link(link, "en")), None);
        // One bracket on each side, the full-width ones too: "(" [0] "（" [1..4) LRI x PDI "）" [11..14) ")" [14].
        assert_eq!(notes::unit("(\u{FF08}\u{2066}x\u{2069}\u{FF09})"), Some(1..14));
    }

    /// What is shared carries no marks — in Arabic either.
    #[test]
    fn what_is_shared_carries_no_marks() {
        let link = "https://mini-kb.hobbyworker.me/ar/";
        assert!(!links::line("مرحبا", Some(link)).contains('\u{2066}'));
        assert!(!links::threads("مرحبا", Some(link), &["MINIKeyboard"]).contains("%E2%81%A6"));
    }
}
