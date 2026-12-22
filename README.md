<p align="center"><img src=".github/icon.png" width="128" height="128" alt="App icon"></p>

<h1 align="center">Macro keyboard configurator for Linux</h1>

<p align="center">
  <img alt="Linux" src="https://img.shields.io/badge/Linux-GTK%204%20·%20libadwaita-4A86CF?logo=linux&logoColor=white">
  <img alt="Flatpak: x86_64 · aarch64" src="https://img.shields.io/badge/Flatpak-x86__64%20·%20aarch64-4A90D9?logo=flatpak&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"></a>
</p>

<p align="center"><a href="https://mini-kb.hobbyworker.me/">Website</a> · <a href="https://hobbyworker.me/en/projects/minikeyboard/">Blog</a> · <a href="mailto:support@hobbyworker.me">Contact</a></p>

<p align="center"><b>English</b> · <a href="docs/README.ko.md">한국어</a> · <a href="docs/README.ar.md">العربية</a> · <a href="docs/README.de.md">Deutsch</a> · <a href="docs/README.es.md">Español</a> · <a href="docs/README.es-419.md">Español (Latinoamérica)</a> · <a href="docs/README.fr.md">Français</a> · <a href="docs/README.hi.md">हिन्दी</a> · <a href="docs/README.id.md">Bahasa Indonesia</a> · <a href="docs/README.it.md">Italiano</a> · <a href="docs/README.ja.md">日本語</a> · <a href="docs/README.nl.md">Nederlands</a> · <a href="docs/README.pl.md">Polski</a> · <a href="docs/README.pt-BR.md">Português (Brasil)</a> · <a href="docs/README.pt-PT.md">Português (Portugal)</a> · <a href="docs/README.ru.md">Русский</a> · <a href="docs/README.sv.md">Svenska</a> · <a href="docs/README.th.md">ไทย</a> · <a href="docs/README.tr.md">Türkçe</a> · <a href="docs/README.vi.md">Tiếng Việt</a> · <a href="docs/README.zh-Hans.md">简体中文</a> · <a href="docs/README.zh-Hant.md">繁體中文</a></p>

A Linux app that writes key settings to small USB macro keyboards — the ones sold with anything from a single
knob to 21 keys, and up to four knobs. For each key and knob action (rotate left, press, rotate right) it sets
key presses, a media key or a mouse action on layers 1–3, and the keyboard's lighting. It is the Linux
counterpart of a macOS app built on the same rules, and speaks the same commands.

<p align="center"><img src=".github/devices.png" width="560" alt="Two small USB macro keyboards: six keys and a knob, twelve keys and two knobs"></p>

| Keyboard | Layout | Reads back | Waits | Lighting | Tried |
|---|---|---|---|---|---|
| `1189:8890` | arranged by you — keys (up to 12), keys per row, knobs (up to 2) | no | no | three modes | yes — 6 keys and a knob |
| vendor `1189` or `514C`, product `8840` · `8842` · `8830`–`8833` · `8850` · `8851`, newer firmware | from what the keyboard says — 26 layouts | when connected | before each press | a mode, and a colour for each of keys 1–16 | yes — `514C:8850`, 12 keys and 2 knobs |
| the same, older firmware | from what the keyboard says | when connected | one per key | a colour and a mode | no |
| the same, not saying what it is | chosen by you — 26 layouts | no | no | a colour and a mode | no |

The `1189:8890` is the keyboard the vendor's Windows tool "MINI KeyBoard" works with; the others are the ones the
vendor's cross-platform app "MINI_KEYBOARD" looks for. The app speaks both tools' commands. Most of the second
kind say how many keys and knobs they have and which firmware they run, and the app draws the layout the vendor's
app would; one that doesn't say gets the one of those layouts you pick. The vendor's app doesn't know the
`1189:8890` and its own tool draws no shape, so its real shape isn't known: you tell the app how many keys and
knobs it has and how many keys are in a row, and it draws a tidy arrangement of that.

The app is available in 22 languages — English, Korean, Japanese, Chinese (Simplified and Traditional), German, Spanish
(Spain and Latin America), French, Italian, Dutch, Portuguese (Brazil and Portugal), Polish, Russian, Swedish, Turkish,
Indonesian, Vietnamese, Thai, Hindi and Arabic — and follows the language of the desktop. Other languages get English.

The source in this repository is MIT licensed. The app icon — in `data/icons/`, and the picture at the top — is
licensed under CC BY-SA 4.0 ([`LICENSES/CC-BY-SA-4.0.txt`](LICENSES/CC-BY-SA-4.0.txt)).

## macOS, Windows, Linux and the web

MINIKeyboard comes in four editions built on the same rules — the same commands, the same 22 languages. The three apps take the same keyboards; the web edition, which runs in the browser, takes them all but the `1189:8890`.

| Repository | GitHub |
|---|---|
| **MINIKeyboardApple**<br><img alt="macOS 14+" src="https://img.shields.io/badge/macOS-14%2B-0A84FF?logo=apple&logoColor=white"> <img alt="Universal: Apple Silicon + Intel" src="https://img.shields.io/badge/Universal-Apple%20Silicon%20%2B%20Intel-5E5CE6"> <img alt="Swift 6" src="https://img.shields.io/badge/Swift-6-F05138?logo=swift&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardApple](https://github.com/hobbyworker/MINIKeyboardApple) |
| **MINIKeyboardWin**<br><img alt="Windows 10 (2004)+ · 11" src="https://img.shields.io/badge/Windows-10%20(2004)%2B%20·%2011-0078D4?logo=windows&logoColor=white"> <img alt="x64 · ARM64" src="https://img.shields.io/badge/x64%20·%20ARM64-5E5CE6"> <img alt=".NET 10 · WinUI 3" src="https://img.shields.io/badge/.NET%2010-WinUI%203-512BD4?logo=dotnet&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardWin](https://github.com/hobbyworker/MINIKeyboardWin) |
| **MINIKeyboardLinux**<br><img alt="Linux" src="https://img.shields.io/badge/Linux-GTK%204%20·%20libadwaita-4A86CF?logo=linux&logoColor=white"> <img alt="Flatpak: x86_64 · aarch64" src="https://img.shields.io/badge/Flatpak-x86__64%20·%20aarch64-4A90D9?logo=flatpak&logoColor=white"> <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardLinux](https://github.com/hobbyworker/MINIKeyboardLinux) |
| **MINIKeyboardWeb**<br><img alt="Chrome · Edge" src="https://img.shields.io/badge/Chrome%20·%20Edge-WebHID-4285F4?logo=googlechrome&logoColor=white"> <img alt="Windows · macOS · Linux" src="https://img.shields.io/badge/Windows%20·%20macOS%20·%20Linux-5E5CE6"> <img alt="TypeScript · Svelte 5" src="https://img.shields.io/badge/TypeScript-Svelte%205-3178C6?logo=typescript&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardWeb](https://github.com/hobbyworker/MINIKeyboardWeb) |

## Download

Open [me.hobbyworker.MINIKeyboard.flatpakref](https://mini-kb.hobbyworker.me/updates/linux/me.hobbyworker.MINIKeyboard.flatpakref) in your software center, or run:

```sh
flatpak install --user https://mini-kb.hobbyworker.me/updates/linux/me.hobbyworker.MINIKeyboard.flatpakref
```

It adds the app's own Flatpak repository, and the first install also fetches the GNOME runtime from Flathub. From then
on your software center — or `flatpak update` — brings new versions. Your settings stay.

Each version is also on the [Releases](https://github.com/hobbyworker/MINIKeyboardLinux/releases) page as a Flatpak
bundle — `MINIKeyboard-<version>-x86_64.flatpak` for Intel and AMD, `-aarch64.flatpak` for ARM — for a PC without a
connection, or for a particular version. A bundle installs with `flatpak install --user <file>` and then takes its
updates from the same repository.

## Letting the app open the keyboard

Linux lets an app open a USB device only when a udev rule gives it to the signed-in user, and a Flatpak can't
install one. The first time, the app says that it needs access: **How to Allow…** shows the commands that write
the rule, with a button to copy them. Run them in a terminal once, then plug the keyboard in again. From a clone
of this repository, the same rule is [`data/60-minikeyboard.rules`](data/60-minikeyboard.rules):

```sh
sudo install -m 644 data/60-minikeyboard.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

- The `1189:8890` is written over USB directly (libusb): its configuration interface has only an OUT endpoint, so
  no driver takes it.
- The others are written through the hidraw device of their first USB interface, as the vendor's app does. The
  keyboard keeps typing meanwhile.

## Building

```sh
make build    # target/release/minikeyboard, for PREFIX (/usr/local unless given)
make install  # after make build: the program, translations, desktop file, metainfo, icons and licences, into DESTDIR/PREFIX
make test     # every crate's tests — no window opens, no keyboard is touched
make check    # rustfmt and clippy; warnings are errors
make run      # a debug build with its translations
```

It needs Rust 1.88 or later and the development files of GTK 4, libadwaita 1.7 or later, libsoup 3 and libusb 1.0 —
on Debian and Ubuntu `libgtk-4-dev libadwaita-1-dev libsoup-3.0-dev libusb-1.0-0-dev`, on Fedora `gtk4-devel
libadwaita-devel libsoup3-devel libusb1-devel` — and gettext's `msgfmt` for the translations.

The app's ID (`me.hobbyworker.MINIKeyboard`), name and links are its own and match the desktop file, metainfo and
icons in `data/`. A fork gives its own at build time: `MINIKEYBOARD_APP_ID` (also the icon's name),
`MINIKEYBOARD_APP_NAME`, `MINIKEYBOARD_COPYRIGHT`, `MINIKEYBOARD_WEBSITE` and `MINIKEYBOARD_ISSUE_URL`. `make build`
takes where the translations are from `PREFIX`; `MINIKEYBOARD_LOCALE_DIR` at run time overrides it, for trying a build.

The app can also tell about new versions itself: a build given `MINIKEYBOARD_UPDATE_FEED` reads that RSS feed at
launch and once a day — unless **Check for updates automatically** is switched off in Preferences — and on
**Check for Updates…**, and shows a banner that links to the new version's download page. The app's own builds don't
use it — Flatpak brings their updates — so they have no such menu item or setting.

The app's own builds also have **Preferences ▸ Sponsor** — Buy Me a Coffee and Share — and a ♥ between Save and
the menu that opens it, which **Show Sponsor button** there hides. The `sponsor` feature brings them
(`make build FEATURES=sponsor`), with SupportKit for GTK in `vendor/supportkit`; the links are
`MINIKEYBOARD_GITHUB_SPONSORS`, `MINIKEYBOARD_KOFI` and `MINIKEYBOARD_SHARE_SITE`. A build without the feature has none
of it.

The **Simulator** submenu lets you try the app without the keyboard in question: pick a `1189:8890`, a layout on
newer firmware, or a keyboard that doesn't say what it is, and the app acts as if it were plugged in — through the same
commands, nothing going to USB. While one is in use, an orange bar at the top of the window says so, and **Back to the
Keyboard on USB** returns. Debug builds offer every kind (the `1189:8890`'s other report IDs, older firmware), and
`MINIKEYBOARD_SIMULATED_KEYBOARD` (for example `8890-3`) starts on one. **Device Log** shows every report written and
every answer.

## Using it

1. Connect the keyboard over USB. The app finds it, and asks a keyboard of the second kind what it is; one that
   answers is read at once.
2. A keyboard that doesn't say its shape asks for its layout the first time — one of the vendor app's layouts, or
   for the `1189:8890` its keys, keys per row and knobs — and how it sits in front of you. The app remembers both
   for that USB ID. **Shape…** and **Rotate** (Ctrl+T) change them later; a keyboard that said its shape only
   turns.
3. Pick a layer, then the key or knob action on the keyboard. Drag a key or knob action onto another to swap the
   two. Drag from an empty spot to choose several, then drag one of them to move them all.
4. Give it an action:
   - **Keys** — hold modifiers (Ctrl, Alt, Shift, Super, and the right-hand ones), then click keys; each click adds
     a press. **Modifiers Only** turns the key into a modifier key. **QWERTY** lays the keys out as on a full-size
     keyboard, **ABC** in groups; only the keys the keyboard takes can be clicked.
   - **Type on Keyboard**, beside **QWERTY** and **ABC** — press keys on your own keyboard instead of clicking them.
     Modifiers held go along, and modifiers pressed alone make it a modifier key. While it is on, shortcuts go to
     the key, not to the app. On Wayland, so do Super, Alt+Tab and the desktop's other shortcuts — GNOME asks the
     first time, and Super+Esc gives them back. On X11 they stay with the desktop.
   - **Multimedia**, **Mouse** — replace what the key did.
   - **LED** — the layer's lights; on newer firmware, select one of keys 1–16 to give it a colour.
   - **Delay** — on firmware that keeps waits.
5. **Save** (Ctrl+S) writes what changed. **Read** (Ctrl+R) asks a keyboard that reads back what it holds.

**Preferences** (Ctrl+,) picks the interface language (one of the 22, or the desktop's) and light or dark; in a
build with an update feed, its General page has the automatic update check. **About MINIKeyboard** has the
version and the open source licenses.

**Preferences ▸ Keyboards** has options for each keyboard you have connected. Keyboards that report the same share
them.

**Preferences ▸ Keyboards ▸ Firmware Workarounds** has **Prevent key repeat after changing the lighting**, on by
default. After its lighting is saved, the `1189:8890`'s firmware repeats a key's first stroke without end — its
maker's software does the same — so the app sends one more save, with no key in it, after the lighting. Off, the app
sends just what the maker's software sends. That keyboard also forgets its lighting when it's unplugged.

For the `1189:8890`, **F13–F24** and **More media keys** add keys its maker's software doesn't offer. They have been
tried on a keyboard with report ID 3, where they are on from the start. With report ID 0 or 2, F13–F24 haven't been
tried and start off, and the other media keys can't be added.

For a keyboard that says what it is, **Communication** sets how the app talks to it. **Automatic** goes by the type
the keyboard reports, and asks a type not tried yet in both ways; **Legacy** and **Standard** fix one of them. If
keys don't read or save right, try another. It is in **Keyboard Information** (ⓘ) too.

## Structure

The rules live in crates whose dependencies point inwards — a layer that reaches outwards doesn't compile.

```
crates/
├── domain/        keyboards, actions, the controls of each layout and what each keyboard can hold; the ports; use cases (the standard library only)
├── datalayer/     the commands of each keyboard and the numbers its controls go by; finding it in sysfs and writing over USB (libusb) or hidraw; simulated keyboards
├── presentation/  view models and the values the screens draw — the layouts' geometry, key and colour tables, the udev rule (no toolkit)
├── ui/            GTK 4 and libadwaita — sees the presentation only; the new-version notice (libsoup)
└── minikeyboard/  the composition root: the only crate that sees them all
po/                translations, one file per language
data/              the desktop file, metainfo and icons, and the udev rule
LICENSES/          the icon's licence (CC BY-SA 4.0)
```

Zero warnings is the bar. Warnings are fixed, not switched off.

## Limitations

- Writing has been tried on two keyboards so far, on Fedora: a `1189:8890` with six keys and a knob, and a `514C:8850`
  with twelve keys and two knobs, on newer firmware, opened through hidraw. The other keyboards are written as their
  vendor's app writes them — the commands are the macOS app's, byte for byte, and tests pin them — but none has been
  tried yet.
- The `1189:8890`, and keyboards that don't say what they are, can't report their settings, so the app shows only
  what was set in it.
- One keyboard is open at a time. With several plugged in, the button beside the connection status chooses which; the
  app opens the one chosen last time, or else the first it finds, a `1189:8890` first.
- A key can't be set to move the mouse or to drag.

## License

MIT — see [LICENSE](LICENSE). The app icon: CC BY-SA 4.0 — see [LICENSES/CC-BY-SA-4.0.txt](LICENSES/CC-BY-SA-4.0.txt).

SupportKit for GTK in `vendor/supportkit` is MIT too; the GitHub, Ko-fi, X and Threads logos in it are their owners',
under the terms in [vendor/supportkit/LICENSES](vendor/supportkit/LICENSES).
