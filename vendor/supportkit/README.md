# SupportKitLinux

The sections of a support pane for GTK 4 and libadwaita apps, in Rust. An app picks the sections it needs and puts them
on its own preferences page — nothing here lays out a whole pane. The words every app shares are here, in 22 languages;
the app hands over only what differs per app: the language it runs in, its name, its links, its message and where its
values live.

| Module | Section | The app hands over |
|---|---|---|
| `sponsor` | **Buy Me a Coffee** — GitHub Sponsors next to Ko-fi's own badge | the two links |
| `share` | **Share** — X · Threads · Copy, the message they send (the user can rewrite it), the hashtags X and Threads add, a toast when copied (in the nearest `adw::ToastOverlay` or `adw::PreferencesDialog`) | default message · link · hashtags · the key for the user's message · settings |
| `sponsor_button` | **Show Sponsor button** — the switch for whether the app's ♥ Sponsor button shows, and its value (3.0.0). Whether to offer it is the app's choice | app name · settings |

Each section is an `adw::PreferencesGroup` with its name ("Show Sponsor button" goes in Buy Me a Coffee's group). The app's
own line on top — "&lt;App&gt; is free. If it's been helpful, your support means a lot." — is the app's to write.

Needs GTK 4.14 and libadwaita 1.6 or later, Rust 1.88. The kit is built with gtk4-rs 0.11 and libadwaita-rs 0.9; the app
uses the same majors, so the build has one of each and the sections are the app's own widget types.

## Taking it into an app

The kit's repository is private. An app takes the kit by copying its public part, as it is at a tag, into its own tree, and
depends on the copy by path:

```sh
scripts/vendor.sh 3.0.0 <app>/vendor/supportkit
```

```toml
[dependencies]
supportkit = { path = "vendor/supportkit" }
```

The copy holds the crate (`Cargo.toml`, `src/`), its words (`words/`) and logos (`images/`), this README and the terms they
come with (`LICENSE`, `LICENSES/`, `REUSE.toml`), and `VENDORED.md` — the tag and commit it was taken at. A new version
replaces the copy whole; nothing is changed in a copy. It is public with the app, so a Flatpak (Flathub) builds it from the
app's own sources, offline: everything the kit needs is in the crate — no build script, nothing to install beside the app.
Links open through `gtk::UriLauncher` — the OpenURI portal in a Flatpak, with no extra permission.

## Using it

```rust
use std::rc::Rc;
use supportkit::share::{self, ShareOptions};
use supportkit::sponsor_button::{self, SponsorButtonSettings};
use supportkit::{SupportSettings, language, sponsor};

// The language the app's interface runs in — its own choice, or the one gettext shows when it follows the system.
let language = language::from_environment(&["en", "ko", "ja", "pt-BR", "pt-PT", "zh-Hans" /* … the app's own */]);
// Where the sections keep their values: the app's settings behind `SupportSettings`, or a file of their own.
let settings: Rc<dyn SupportSettings> = Rc::new(supportkit::JsonFileSettings::load(config_dir.join("support.json")));

page.add(&intro);   // the app's own line
let coffee = sponsor::section(Some("https://github.com/sponsors/<account>"), Some("https://ko-fi.com/<account>"), language);
coffee.add(&sponsor_button::row("<App>", settings.clone(), &SponsorButtonSettings::default(), language));   // only if offered
page.add(&coffee);
page.add(&share::section(
    &ShareOptions {
        default_message: &gettext("<App> — …"),       // in the app's language
        link: Some("https://<site>/<language>/"),      // None shares the message alone and leaves out the note
        hashtags: &["<App>"],                          // added on X and Threads only; none adds none
        message_key: "share.customMessage",            // nothing is kept while the message is the default
    },
    settings.clone(),
    language,
));
```

An app that offers "Show Sponsor button" reads it where it lays its ♥ Sponsor button out — shown, where it is easy to see;
hidden, not at all — and follows the switch as the user flips it:

```rust
heart.set_visible(sponsor_button::is_shown(&SponsorButtonSettings::default(), &*settings));
row.connect_active_notify(move |row| heart.set_visible(row.is_active()));   // the row from sponsor_button::row
```

## Show Sponsor button (3.0.0)

- **Offering it is the app's choice**: an app that lets the user show or hide its ♥ Sponsor button (the one that opens its
  sponsor page) adds the row; an app that always shows its button doesn't. SupportKitApple's and SupportKitWin's, the same.
- **The switch** (`sponsor_button::row`): "Show Sponsor button" with a line under it, an `adw::SwitchRow`, in Buy Me a
  Coffee's group under the buttons — `sponsor::section(…).add(&sponsor_button::row(…))`: the next row on the same card.
  `sponsor_button::section` puts it in a group of its own, for an app with no sponsor section.
- **The value** (`sponsor_button::is_shown`): nothing kept means shown. Its key is `SponsorButtonSettings::shown_key`
  (`sponsor.buttonShown`), which an app can change. Where and how the button goes is the app's.
- Hidden, the button is gone, not sponsoring: the sponsor page still has it all — the line under the switch says so.

## Words — built in, in the app's language

- The words are tables built into the crate (`words/<Section>.json`), not a gettext domain: nothing to install, nothing for
  the app's translation files to carry. They are made from the macOS · iOS kit's catalogs (`make l10n`), so the kits say
  the same on every platform. English is the source; Korean is the draft the others are translated from.
- Each section takes the language the app runs in (`"ko"`, `"pt-BR"`, `"zh-Hant"` — or gettext's `ko_KR.UTF-8`,
  `pt_BR`, `zh_TW`): the app's language, not the system's, so an app that runs in English because it has no German never
  shows German sections. A language the kit lacks reads in English; a close variant reads in that (`zh_HK` → `zh-Hant`,
  `es_MX` → `es-419`, `pt_AO` → `pt-PT`; a bare `pt` is Portugal's, as gettext names it).
- `language::from_environment(app_languages)` finds the language a gettext app shows when it follows the system: the first
  entry of `LANGUAGE` (unless the locale is `C`), else the locale of messages, that the app has a catalog for — tried with
  its region and without, its catalogs named as GNOME names them (`pt`, `pt_BR`, `zh_CN`, `zh_TW`, `es_419`).
- The 22 languages: ar · de · en · es · es-419 · fr · hi · id · it · ja · ko · nl · pl · pt-BR · pt-PT · ru · sv · th · tr ·
  vi · zh-Hans · zh-Hant. Proper names stay as they are: `Sponsor` (GitHub's word on its button), `GitHub Sponsors`, `X`,
  `Threads`.

## Right to left

GTK lays a widget out by the default direction, which the app sets for its language (`gtk::Widget::set_default_direction`);
the sections follow it. A paragraph, though, takes its direction from its first letter — and an app's sentence often begins
with its Latin name ("MINIKeyboard …"). So in a language written right to left the sentences the sections are handed (the
default share message) start with a right-to-left mark (U+200F, `language::directed`); an app can do
the same for its own labels. The two badges and the share buttons keep their order in every language, as do the parts of
GitHub's button. In a language written right to left the link and the hashtags in the notes under the message are
left-to-right isolates (LRI … PDI) — bare, the link's last `/` and a tag's `#` would land on the other side — and stay whole
with their brackets: a narrow note breaks before them, not inside. What the buttons share carries no marks.

## Settings

The sections keep what they remember — the user's own message, the Sponsor button's switch — through `SupportSettings`,
seven calls under keys the app chooses; missing means "as at first". `MemorySettings` keeps them in memory,
`JsonFileSettings` in a small JSON file of their own, written on every change.

## Licenses

The code and the words are under the MIT License (`LICENSE`). The logos in `images/` are not: each is its owner's, under
its owner's terms — GitHub's mark, Ko-fi's badge, the X logo and the Threads logo (`LICENSES/LicenseRef-*.txt`, and
`REUSE.toml` for which file is which).

## Developing

```sh
make test     # the rules, the words, and the sections as widgets — the widget tests need a display (xvfb-run -a make test)
make check    # rustfmt and clippy; warnings are errors
make l10n     # words/ again from the macOS · iOS kit's catalogs
scripts/vendor.sh <tag> <destination>   # the public part at a tag, copied into an app
```

The version is the kit family's: the same `major.minor` as the macOS · iOS and Windows kits means the same sections, words
and rules (this one has no review prompt and no tip jar — those are app stores'). A fix to this kit alone moves its patch
number.

## Changes

### 3.0.0 (2026-12-09)

The thank-you note is gone: the `thanks` module — its switch, `is_enabled`, the banner (`ThanksBanner`), the words and the
old rule kept in 2.7.0 — and its words file. The kit no longer has a note that asks for support (the user, 2026-12-09). New:
"Show Sponsor button" (`sponsor_button`) — a switch for whether the app's ♥ Sponsor button shows (`row`, `section`), its
value (`is_shown`, key `sponsor.buttonShown`, shown unless turned off) and two words in 22 languages; whether to offer it is
the app's choice. This kit has no rating prompt; the macOS · iOS and Windows kits now leave when to ask for a rating to the
app. A breaking change, so 3.0.0 — every kit of the family at the same number.

### 2.7.0 (2026-12-09)

When the thank-you note shows is the app's to decide. Since 2.5.0 the kit counted the app's successes and said when — from
a given success on, once per app version — but that was never decided for the kit: it had been carried over from a rating
prompt's rule. Now the conditions, and the values they need, are the app's; the kit brings the switch (`thanks::row`, key
`thanks.promptsEnabled`) and `thanks::is_enabled` to read it before showing the note, the banner (`ThanksBanner`) and the
words. The old rule, `thanks::record_success`, stays as it was in this version — an app that calls it keeps building, with
no deprecation warning (`-D warnings` builds) — and goes in the next one. `MemorySettings::is_empty` is new. The same in
every kit of the family, all at 2.7.0.

### 2.6.1 (2026-12-08)

In Arabic a narrow note under the message breaks before the link, not inside it: the link stays whole with its brackets
(a Pango `allow_breaks` attribute over them), and so do the tags. Broken inside — in a narrow window, at the hyphen of
`mini-kb` — each half was laid out on its own line and they landed at the lines' far ends. The other languages wrap as
before. The examples in the code and its tests name no other app (`MyApp`), as a copy is public with the app that takes it.
Only this kit and SupportKitWeb change, each at its patch number.

### 2.6.0 (2026-12-08)

The note's switch goes in Buy Me a Coffee's group, under the buttons (`thanks::row`): on its own after Share it was unclear
what it belonged to. The buttons' row and the share section's content are now `adw::PreferencesRow`s, so they sit on their
group's card in every libadwaita — 1.7 kept a plain `GtkListBoxRow` out of the list, off the card, and a row added after it
landed above it. The same layout in every kit of the family.

The repository stays private: an app takes the kit by copying it at a tag into its own public tree (`scripts/vendor.sh`) instead
of depending on it by git.

### 2.5.1 (2026-12-08)

In Arabic the app's sentences read right to left: the default share message and the note in the banner start with a
right-to-left mark (`language::directed`), so a sentence that begins with the app's Latin name no longer lays out left to
right — in the message box, in the banner, and in the post on X or Threads. The other languages are as before. The same fix
in every kit of the family, each at its patch number.

### 2.5.0 (2026-12-08)

The first version: Buy Me a Coffee, Share and the thank-you note, in 22 languages. First used by MINIKeyboard's Linux app.
