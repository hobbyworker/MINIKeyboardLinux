//! The sections of a support pane for GTK 4 and libadwaita apps: Buy Me a Coffee (GitHub Sponsors · Ko-fi), Share (X ·
//! Threads · Copy and the message they send, which the user can rewrite) and "Show Sponsor button" (the user's choice
//! whether the app's ♥ Sponsor button shows, for an app that offers it). An app picks the sections it needs and puts them on its own preferences page — nothing here lays out a
//! whole pane. The words every app shares are here, in 22 languages; the app hands over only what differs per app — the
//! language it runs in, its name, its links, its message and where its values live.
//!
//! SupportKitApple's and SupportKitWin's Linux pair: at the same version, the same sections, the same words and the same
//! rules. Links open through the desktop's handler — the OpenURI portal in a Flatpak (`gtk::UriLauncher`).

pub mod language;
mod platform;
pub mod settings;
pub mod share;
pub mod sponsor;
pub mod sponsor_button;
mod words;

pub use settings::{JsonFileSettings, MemorySettings, SupportSettings};

/// The kit's version — SupportKitApple's and SupportKitWin's: the same number is the same sections, words and rules.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
