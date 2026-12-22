<p align="center"><img src="../.github/icon.png" width="128" height="128" alt="Pictogram van de app"></p>

<h1 align="center">Macrotoetsenbord instellen op Linux</h1>

<p align="center">
  <img alt="Linux" src="https://img.shields.io/badge/Linux-GTK%204%20·%20libadwaita-4A86CF?logo=linux&logoColor=white">
  <img alt="Flatpak: x86_64 · aarch64" src="https://img.shields.io/badge/Flatpak-x86__64%20·%20aarch64-4A90D9?logo=flatpak&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white">
  <a href="../LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"></a>
</p>

<p align="center"><a href="https://mini-kb.hobbyworker.me/nl/">Website</a> · <a href="https://hobbyworker.me/nl/projects/minikeyboard/">Blog</a> · <a href="mailto:support@hobbyworker.me">Contact</a></p>

<p align="center"><a href="../README.md">English</a> · <a href="README.ko.md">한국어</a> · <a href="README.ar.md">العربية</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.es-419.md">Español (Latinoamérica)</a> · <a href="README.fr.md">Français</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.it.md">Italiano</a> · <a href="README.ja.md">日本語</a> · <b>Nederlands</b> · <a href="README.pl.md">Polski</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.pt-PT.md">Português (Portugal)</a> · <a href="README.ru.md">Русский</a> · <a href="README.sv.md">Svenska</a> · <a href="README.th.md">ไทย</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-Hans.md">简体中文</a> · <a href="README.zh-Hant.md">繁體中文</a></p>

Een Linux-app die toetsinstellingen naar kleine USB-macrotoetsenborden schrijft – de toetsenborden die te koop zijn
met alles van één draaiknop tot 21 toetsen, en met maximaal vier draaiknoppen. Voor elke actie van een toets of
draaiknop (linksom draaien, indrukken, rechtsom draaien) stelt de app op de lagen 1–3 toetsaanslagen, een mediatoets
of een muisactie in, en daarnaast de verlichting van het toetsenbord. Het is de Linux-tegenhanger van een macOS-app
die op dezelfde regels is gebouwd, en gebruikt dezelfde commando's.

<p align="center"><img src="../.github/devices.png" width="560" alt="Twee kleine USB-macrotoetsenborden: zes toetsen en een draaiknop, twaalf toetsen en twee draaiknoppen"></p>

| Toetsenbord | Indeling | Uitlezen | Vertraging | Verlichting | Getest |
|---|---|---|---|---|---|
| `1189:8890` | stel je zelf in – toetsen (maximaal 12), toetsen per rij, draaiknoppen (maximaal 2) | nee | geen | drie modi | ja – 6 toetsen en een draaiknop |
| fabrikant `1189` of `514C`, product `8840` · `8842` · `8830`–`8833` · `8850` · `8851`, nieuwere firmware | zoals het toetsenbord meldt – 26 indelingen | bij het verbinden | vóór elke toetsaanslag | een modus, en een kleur voor elk van de toetsen 1–16 | ja – `514C:8850`, 12 toetsen en 2 draaiknoppen |
| dezelfde, oudere firmware | zoals het toetsenbord meldt | bij het verbinden | één per toets | een kleur en een modus | nee |
| dezelfde, die hun type niet doorgeven | kies je zelf – 26 indelingen | nee | geen | een kleur en een modus | nee |

De `1189:8890` is het toetsenbord waarmee de Windows-tool ‘MINI KeyBoard’ van de fabrikant werkt; de andere zijn de
toetsenborden waarnaar de platformonafhankelijke app ‘MINI_KEYBOARD’ van de fabrikant zoekt. De app gebruikt de
commando's van beide tools. De meeste toetsenborden van de tweede soort geven door hoeveel toetsen en draaiknoppen
ze hebben en welke firmware erop draait, en dan tekent de app de indeling zoals de app van de fabrikant dat zou doen;
een toetsenbord dat dat niet doorgeeft, krijgt de indeling die je daaruit kiest. De app van de fabrikant kent de
`1189:8890` niet en de eigen tool van dat toetsenbord tekent geen vorm, dus de echte vorm is onbekend: je geeft aan
hoeveel toetsen en draaiknoppen het heeft en hoeveel toetsen er op een rij staan, en de app tekent daar een nette
indeling van.

De app is beschikbaar in 22 talen – Engels, Koreaans, Japans, Chinees (vereenvoudigd en traditioneel), Duits, Spaans
(Spanje en Latijns-Amerika), Frans, Italiaans, Nederlands, Portugees (Brazilië en Portugal), Pools, Russisch, Zweeds,
Turks, Indonesisch, Vietnamees, Thai, Hindi en Arabisch – en volgt de taal van de desktop. In andere talen verschijnt
de app in het Engels.

De broncode in deze repository valt onder de MIT-licentie. Het pictogram van de app – in `data/icons/`, en de
afbeelding bovenaan – valt onder CC BY-SA 4.0 ([`LICENSES/CC-BY-SA-4.0.txt`](../LICENSES/CC-BY-SA-4.0.txt)).

## macOS, Windows, Linux en het web

MINIKeyboard bestaat in vier edities die op dezelfde regels zijn gebouwd – dezelfde commando's, dezelfde 22 talen. De drie apps ondersteunen dezelfde toetsenborden; de webeditie, die in de browser draait, ondersteunt ze allemaal behalve de `1189:8890`.

| Repository | GitHub |
|---|---|
| **MINIKeyboardApple**<br><img alt="macOS 14+" src="https://img.shields.io/badge/macOS-14%2B-0A84FF?logo=apple&logoColor=white"> <img alt="Universal: Apple Silicon + Intel" src="https://img.shields.io/badge/Universal-Apple%20Silicon%20%2B%20Intel-5E5CE6"> <img alt="Swift 6" src="https://img.shields.io/badge/Swift-6-F05138?logo=swift&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardApple](https://github.com/hobbyworker/MINIKeyboardApple) |
| **MINIKeyboardWin**<br><img alt="Windows 10 (2004)+ · 11" src="https://img.shields.io/badge/Windows-10%20(2004)%2B%20·%2011-0078D4?logo=windows&logoColor=white"> <img alt="x64 · ARM64" src="https://img.shields.io/badge/x64%20·%20ARM64-5E5CE6"> <img alt=".NET 10 · WinUI 3" src="https://img.shields.io/badge/.NET%2010-WinUI%203-512BD4?logo=dotnet&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardWin](https://github.com/hobbyworker/MINIKeyboardWin) |
| **MINIKeyboardLinux**<br><img alt="Linux" src="https://img.shields.io/badge/Linux-GTK%204%20·%20libadwaita-4A86CF?logo=linux&logoColor=white"> <img alt="Flatpak: x86_64 · aarch64" src="https://img.shields.io/badge/Flatpak-x86__64%20·%20aarch64-4A90D9?logo=flatpak&logoColor=white"> <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardLinux](https://github.com/hobbyworker/MINIKeyboardLinux) |
| **MINIKeyboardWeb**<br><img alt="Chrome · Edge" src="https://img.shields.io/badge/Chrome%20·%20Edge-WebHID-4285F4?logo=googlechrome&logoColor=white"> <img alt="Windows · macOS · Linux" src="https://img.shields.io/badge/Windows%20·%20macOS%20·%20Linux-5E5CE6"> <img alt="TypeScript · Svelte 5" src="https://img.shields.io/badge/TypeScript-Svelte%205-3178C6?logo=typescript&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardWeb](https://github.com/hobbyworker/MINIKeyboardWeb) |

## Downloaden

Open [me.hobbyworker.MINIKeyboard.flatpakref](https://mini-kb.hobbyworker.me/updates/linux/me.hobbyworker.MINIKeyboard.flatpakref) in je softwarecentrum, of voer dit uit:

```sh
flatpak install --user https://mini-kb.hobbyworker.me/updates/linux/me.hobbyworker.MINIKeyboard.flatpakref
```

Dit voegt de eigen Flatpak-repository van de app toe, en bij de eerste installatie wordt ook de GNOME-runtime van
Flathub opgehaald. Daarna brengt je softwarecentrum – of `flatpak update` – de nieuwe versies binnen. Je instellingen
blijven behouden.

Elke versie staat ook als Flatpak-bundel op de pagina
[Releases](https://github.com/hobbyworker/MINIKeyboardLinux/releases) – `MINIKeyboard-<versie>-x86_64.flatpak` voor
Intel en AMD, `-aarch64.flatpak` voor ARM – voor een pc zonder internetverbinding, of als je een bepaalde versie nodig
hebt. Een bundel installeer je met `flatpak install --user <bestand>`, en daarna haalt hij zijn updates uit dezelfde
repository.

## De app toegang geven tot het toetsenbord

Linux laat een app een USB-apparaat alleen openen als een udev-regel de aangemelde gebruiker toegang tot dat apparaat
geeft, en een Flatpak kan zo'n regel niet installeren. De eerste keer meldt de app dat hij toegang nodig heeft:
**Toegang instellen…** toont de opdrachten die de regel schrijven, met een knop om ze te kopiëren. Voer ze één keer
uit in een terminal en sluit het toetsenbord daarna opnieuw aan. In een kloon van deze repository is dezelfde regel
[`data/60-minikeyboard.rules`](../data/60-minikeyboard.rules):

```sh
sudo install -m 644 data/60-minikeyboard.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

- Naar de `1189:8890` wordt rechtstreeks via USB geschreven (libusb): de configuratie-interface ervan heeft alleen
  een OUT-endpoint, dus geen enkele driver neemt hem over.
- Naar de andere wordt geschreven via het hidraw-apparaat van hun eerste USB-interface, zoals de app van de
  fabrikant dat doet. Het toetsenbord blijft intussen gewoon typen.

## Bouwen

```sh
make build    # target/release/minikeyboard, voor PREFIX (/usr/local als er niets is opgegeven)
make install  # na make build: het programma, de vertalingen, het desktopbestand, de metainfo, de pictogrammen en de licenties, naar DESTDIR/PREFIX
make test     # de tests van elke crate – er opent geen venster en er wordt geen toetsenbord aangeraakt
make check    # rustfmt en clippy; waarschuwingen zijn fouten
make run      # een debug-build met zijn vertalingen
```

Je hebt Rust 1.88 of nieuwer nodig en de ontwikkelbestanden van GTK 4, libadwaita 1.7 of nieuwer, libsoup 3 en
libusb 1.0 – op Debian en Ubuntu `libgtk-4-dev libadwaita-1-dev libsoup-3.0-dev libusb-1.0-0-dev`, op Fedora
`gtk4-devel libadwaita-devel libsoup3-devel libusb1-devel` – en `msgfmt` van gettext voor de vertalingen.

De ID (`me.hobbyworker.MINIKeyboard`), de naam en de links van de app zijn van de app zelf en passen bij het
desktopbestand, de metainfo en de pictogrammen in `data/`. Een fork geeft bij het bouwen zijn eigen waarden op:
`MINIKEYBOARD_APP_ID` (ook de naam van het pictogram), `MINIKEYBOARD_APP_NAME`, `MINIKEYBOARD_COPYRIGHT`,
`MINIKEYBOARD_WEBSITE` en `MINIKEYBOARD_ISSUE_URL`. Waar de vertalingen staan, haalt `make build` uit `PREFIX`;
`MINIKEYBOARD_LOCALE_DIR` overschrijft dat tijdens het uitvoeren, om een build uit te proberen.

De app kan ook zelf nieuwe versies melden: een build met `MINIKEYBOARD_UPDATE_FEED` leest die RSS-feed bij het starten
en eens per dag – tenzij **Controleer automatisch op updates** in Voorkeuren is uitgeschakeld – en bij **Controleer op
updates…**, en toont dan een banner met een link naar de downloadpagina van de nieuwe versie. De eigen builds van de
app gebruiken dit niet – Flatpak zorgt voor hun updates – en hebben dus geen menu-onderdeel of instelling hiervoor.

De eigen builds van de app hebben ook **Voorkeuren ▸ Steunen** – ‘Trakteer me op een koffie’ en ‘Delen’ – en tussen
‘Bewaar’ en het menu een ♥ dat die pagina opent; met **Knop Steunen tonen** op die pagina verberg je het. De feature
`sponsor` brengt beide mee (`make build FEATURES=sponsor`), met SupportKit for GTK in `vendor/supportkit`; de links zijn
`MINIKEYBOARD_GITHUB_SPONSORS`, `MINIKEYBOARD_KOFI` en `MINIKEYBOARD_SHARE_SITE`. Een build zonder die feature heeft
daar niets van.

Met het submenu **Simulator** probeer je de app uit zonder het toetsenbord in kwestie: kies een `1189:8890`, een
indeling op nieuwere firmware of een toetsenbord dat zijn type niet doorgeeft, en de app gedraagt zich alsof het is
aangesloten – met dezelfde commando's, zonder dat er iets naar USB gaat. Zolang er een gesimuleerd toetsenbord in gebruik is, meldt een oranje
balk boven in het venster dat, en met **Terug naar toetsenbord via USB** keer je terug. Debug-builds bieden elke soort
aan (de andere report-ID's van de `1189:8890`, oudere firmware), en `MINIKEYBOARD_SIMULATED_KEYBOARD` (bijvoorbeeld
`8890-3`) laat de app met een daarvan starten. **Apparaatlogboek** toont elk geschreven report en elk antwoord.

## Gebruik

1. Sluit het toetsenbord aan via USB. De app vindt het en vraagt een toetsenbord van de tweede soort naar zijn type;
   een toetsenbord dat antwoordt, wordt meteen uitgelezen.
2. Bij een toetsenbord dat zijn vorm niet doorgeeft, kies je de eerste keer de indeling – een van de indelingen uit
   de app van de fabrikant, of voor de `1189:8890` het aantal toetsen, toetsen per rij en draaiknoppen – en hoe het
   voor je ligt. De app onthoudt beide voor die USB-ID. Met **Vorm…** en **Roteer** (Ctrl+T) wijzig je ze later; een
   toetsenbord dat zijn vorm heeft doorgegeven, kun je alleen roteren.
3. Kies een laag en daarna op het toetsenbord de toets of de actie van de draaiknop. Sleep een toets of een actie van
   een draaiknop naar een andere om ze om te wisselen. Sleep vanaf een lege plek om er meerdere te selecteren en
   sleep er daarna een van om ze allemaal te verplaatsen.
4. Geef er een actie aan:
   - **Toetsen** – houd speciale toetsen ingedrukt (Ctrl, Alt, Shift, Super en die aan de rechterkant) en klik dan
     op toetsen; elke klik voegt een toetsaanslag toe. **Alleen speciale toetsen** maakt van de toets een speciale
     toets. **QWERTY** legt de toetsen neer zoals op een volledig toetsenbord, **ABC** in groepen; alleen toetsen die
     het toetsenbord ondersteunt, zijn aan te klikken.
   - **Typen op toetsenbord**, naast **QWERTY** en **ABC** – druk op de toetsen van je eigen toetsenbord in plaats
     van erop te klikken. Ingedrukte speciale toetsen gaan mee, en alleen speciale toetsen indrukken maakt er een
     speciale toets van. Zolang dit aanstaat, gaan toetscombinaties naar de toets en niet naar de app. Onder Wayland
     geldt dat ook voor Super, Alt+Tab en de andere sneltoetsen van het bureaublad – GNOME vraagt er de eerste keer
     om, en Super+Esc geeft ze terug. Onder X11 blijven ze bij het bureaublad.
   - **Multimedia**, **Muis** – vervangen wat de toets eerst deed.
   - **LED** – de verlichting van de laag; op nieuwere firmware selecteer je een van de toetsen 1–16 om die een kleur
     te geven.
   - **Vertraging** – op firmware die wachttijden onthoudt.
5. **Bewaar** (Ctrl+S) schrijft wat er gewijzigd is. **Lees uit** (Ctrl+R) haalt op wat er op een toetsenbord staat,
   als dat toetsenbord kan worden uitgelezen.

In **Voorkeuren** (Ctrl+,) kies je de taal van de interface (een van de 22, of die van de desktop) en licht of
donker; in een build met een updatefeed staat de automatische updatecontrole op de pagina Algemeen. **Over
MINIKeyboard** bevat de versie en de opensourcelicenties.

**Voorkeuren ▸ Toetsenborden** heeft opties voor elk toetsenbord dat je hebt aangesloten. Toetsenborden die hetzelfde
doorgeven, delen ze.

Onder **Voorkeuren ▸ Toetsenborden ▸ Firmwarefouten omzeilen** staat **Voorkom toetsherhaling na het wijzigen van de
verlichting**, standaard ingeschakeld. Nadat de verlichting is bewaard, herhaalt de firmware van de `1189:8890`
eindeloos het eerste teken van een toets – de software van de fabrikant doet hetzelfde – en daarom stuurt de app na
de verlichting nog een bewaaropdracht, zonder toets erin. Als dit is uitgeschakeld, stuurt de app alleen wat de
software van de fabrikant ook stuurt. Dat toetsenbord vergeet bovendien zijn verlichting wanneer je het loskoppelt.

Voor de `1189:8890` voegen **F13–F24** en **Meer multimediatoetsen** toetsen toe die de software van de fabrikant
niet biedt. Ze zijn getest op een toetsenbord met report-ID 3; daar staan ze meteen aan. Met report-ID 0 of 2 is
F13–F24 niet getest en staat het eerst uit, en kunnen de andere multimediatoetsen niet worden toegevoegd.

Voor een toetsenbord dat zijn type doorgeeft, bepaalt **Communicatie** hoe de app ermee praat. **Automatisch** volgt
het doorgegeven type en probeert bij een nog niet getest type beide manieren; **Ouder** en **Standaard** leggen er
een vast. Worden toetsen niet goed uitgelezen of bewaard, probeer dan een andere. Je vindt dit ook in
**Toetsenbordinformatie** (ⓘ).

## Structuur

De regels zitten in crates waarvan de afhankelijkheden naar binnen wijzen – een laag die naar buiten reikt, compileert
niet.

```
crates/
├── domain/        toetsenborden, acties, de bedieningselementen van elke indeling en wat elk toetsenbord kan bevatten; de poorten; use cases (alleen de standaardbibliotheek)
├── datalayer/     de commando's van elk toetsenbord en de nummers van zijn bedieningselementen; het toetsenbord vinden in sysfs en schrijven via USB (libusb) of hidraw; gesimuleerde toetsenborden
├── presentation/  viewmodels en de waarden die de schermen tekenen – de geometrie van de indelingen, toets- en kleurtabellen, de udev-regel (geen toolkit)
├── ui/            GTK 4 en libadwaita – ziet alleen de presentatielaag; de melding van nieuwe versies (libsoup)
└── minikeyboard/  de composition root: de enige crate die ze allemaal ziet
po/                vertalingen, één bestand per taal
data/              het desktopbestand, de metainfo en de pictogrammen, en de udev-regel
LICENSES/          de licentie van het pictogram (CC BY-SA 4.0)
```

Nul waarschuwingen is de norm. Waarschuwingen worden opgelost, niet uitgeschakeld.

## Beperkingen

- Schrijven is tot nu toe op Fedora getest op twee toetsenborden: een `1189:8890` met zes toetsen en een draaiknop,
  en een `514C:8850` met twaalf toetsen en twee draaiknoppen, op nieuwere firmware, geopend via hidraw. Naar de
  andere toetsenborden wordt geschreven zoals de app van hun fabrikant dat doet – de commando's zijn byte voor byte
  die van de macOS-app, en tests leggen ze vast – maar op een echt toetsenbord is er nog geen getest.
- De `1189:8890` en toetsenborden die hun type niet doorgeven, kunnen hun instellingen niet melden, dus de app toont
  alleen wat erin is ingesteld.
- Er is steeds één toetsenbord geopend. Zijn er meerdere aangesloten, dan kies je met de knop naast de
  verbindingsstatus welk toetsenbord; de app opent het toetsenbord dat de vorige keer is gekozen, en anders het eerste
  dat hij vindt, waarbij een `1189:8890` voorgaat.
- Een toets kan de muis niet bewegen en ook niet slepen.

## Licentie

MIT – zie [LICENSE](../LICENSE). Het pictogram van de app: CC BY-SA 4.0 – zie [LICENSES/CC-BY-SA-4.0.txt](../LICENSES/CC-BY-SA-4.0.txt).

SupportKit for GTK in `vendor/supportkit` valt ook onder MIT; de logo's van GitHub, Ko-fi, X en Threads daarin zijn
van hun eigenaars, onder de voorwaarden in [vendor/supportkit/LICENSES](../vendor/supportkit/LICENSES).
