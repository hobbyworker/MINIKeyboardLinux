//! What the sections ask of the desktop, in one place: open a link, write the clipboard, say that something happened —
//! and the look they share (`style.css`, the logos). SupportKitApple's and SupportKitWin's `SupportPlatform`.

use std::cell::{Cell, RefCell};

use adw::prelude::*;
use gtk::{gdk, gio, glib};

/// Opens `uri` in the app that handles it — the browser. In a Flatpak it goes through the OpenURI portal.
pub(crate) fn open(from: &impl IsA<gtk::Widget>, uri: &str) {
    let window = from.root().and_downcast::<gtk::Window>();
    gtk::UriLauncher::new(uri).launch(window.as_ref(), gio::Cancellable::NONE, |_| {});
}

/// Puts `text` on the clipboard. The clipboard is written, never read.
pub(crate) fn copy(from: &impl IsA<gtk::Widget>, text: &str) {
    from.clipboard().set_text(text);
}

/// A short note that something happened — "Copied to clipboard" — as a toast where the window shows its toasts: the nearest
/// toast overlay or preferences dialog above `from`. With neither, a screen reader is told.
pub(crate) fn toast(from: &impl IsA<gtk::Widget>, text: &str) {
    let mut ancestor = from.parent();
    while let Some(widget) = ancestor {
        if let Some(overlay) = widget.downcast_ref::<adw::ToastOverlay>() {
            overlay.add_toast(adw::Toast::new(text));
            return;
        }
        if let Some(dialog) = widget.downcast_ref::<adw::PreferencesDialog>() {
            dialog.add_toast(adw::Toast::new(text));
            return;
        }
        ancestor = widget.parent();
    }
    from.upcast_ref::<gtk::Widget>().announce(text, gtk::AccessibleAnnouncementPriority::Medium);
}

/// The sections' own look, added once to the display: every class is `supportkit-…`, so nothing of the app's is touched.
pub(crate) fn ensure_style() {
    thread_local! {
        static ADDED: Cell<bool> = const { Cell::new(false) };
    }
    if ADDED.get() {
        return;
    }
    let Some(display) = gdk::Display::default() else { return };
    let provider = gtk::CssProvider::new();
    provider.load_from_string(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    ADDED.set(true);
}

/// A logo or badge built into the crate.
pub(crate) fn picture(png: &'static [u8]) -> Option<gdk::Texture> {
    gdk::Texture::from_bytes(&glib::Bytes::from_static(png)).ok()
}

/// The logos in two colours — black on a light theme, white on a dark one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Logo {
    pub(crate) light: &'static [u8],
    pub(crate) dark: &'static [u8],
}

pub(crate) const GITHUB_MARK: &[u8] = include_bytes!("../images/github-white.png");
pub(crate) const KOFI: Logo =
    Logo { light: include_bytes!("../images/kofi-blue.png"), dark: include_bytes!("../images/kofi-beige.png") };
pub(crate) const X: Logo =
    Logo { light: include_bytes!("../images/x-black.png"), dark: include_bytes!("../images/x-white.png") };
pub(crate) const THREADS: Logo =
    Logo { light: include_bytes!("../images/threads-black.png"), dark: include_bytes!("../images/threads-white.png") };

/// An image of `logo` that follows the app's light or dark — as long as the image lives.
pub(crate) fn logo_image(logo: Logo, size: i32) -> gtk::Image {
    let image = gtk::Image::new();
    image.set_pixel_size(size);
    follow_dark(&image, move |image, dark| {
        image.set_paintable(picture(if dark { logo.dark } else { logo.light }).as_ref())
    });
    image
}

/// A picture of `logo` that follows the app's light or dark.
pub(crate) fn logo_picture(logo: Logo) -> gtk::Picture {
    let picture = gtk::Picture::new();
    follow_dark(&picture, move |picture, dark| {
        picture.set_paintable(self::picture(if dark { logo.dark } else { logo.light }).as_ref());
    });
    picture
}

/// Calls `paint` with whether the app is dark now, and again each time that changes, until `widget` goes.
fn follow_dark<W: IsA<gtk::Widget>>(widget: &W, paint: impl Fn(&W, bool) + 'static) {
    let manager = adw::StyleManager::default();
    paint(widget, manager.is_dark());
    let weak = widget.downgrade();
    let handler = manager.connect_dark_notify(move |manager| {
        if let Some(widget) = weak.upgrade() {
            paint(&widget, manager.is_dark());
        }
    });
    let handler = RefCell::new(Some(handler));
    widget.connect_destroy(move |_| {
        if let Some(handler) = handler.take() {
            adw::StyleManager::default().disconnect(handler);
        }
    });
}
