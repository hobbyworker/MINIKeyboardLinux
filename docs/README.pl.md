<p align="center"><img src="../.github/icon.png" width="128" height="128" alt="Ikona aplikacji"></p>

<h1 align="center">Konfigurator klawiatur makro na Linuksa</h1>

<p align="center">
  <img alt="Linux" src="https://img.shields.io/badge/Linux-GTK%204%20·%20libadwaita-4A86CF?logo=linux&logoColor=white">
  <img alt="Flatpak: x86_64 · aarch64" src="https://img.shields.io/badge/Flatpak-x86__64%20·%20aarch64-4A90D9?logo=flatpak&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white">
  <a href="../LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"></a>
</p>

<p align="center"><a href="https://mini-kb.hobbyworker.me/pl/">Strona</a> · <a href="https://hobbyworker.me/pl/projects/minikeyboard/">Blog</a> · <a href="mailto:support@hobbyworker.me">Kontakt</a></p>

<p align="center"><a href="../README.md">English</a> · <a href="README.ko.md">한국어</a> · <a href="README.ar.md">العربية</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.es-419.md">Español (Latinoamérica)</a> · <a href="README.fr.md">Français</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.it.md">Italiano</a> · <a href="README.ja.md">日本語</a> · <a href="README.nl.md">Nederlands</a> · <b>Polski</b> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.pt-PT.md">Português (Portugal)</a> · <a href="README.ru.md">Русский</a> · <a href="README.sv.md">Svenska</a> · <a href="README.th.md">ไทย</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-Hans.md">简体中文</a> · <a href="README.zh-Hant.md">繁體中文</a></p>

Aplikacja na Linuksa, która zapisuje ustawienia klawiszy w małych klawiaturach makro USB. Takie klawiatury sprzedaje
się w wielu wersjach: od modeli z jednym pokrętłem po modele z 21 klawiszami, z maksymalnie czterema pokrętłami. Dla
każdego klawisza i każdej akcji pokrętła (obrót w lewo, naciśnięcie, obrót w prawo) aplikacja ustawia na warstwach 1–3
naciśnięcia klawiszy, klawisz multimedialny lub akcję myszy, a także podświetlenie klawiatury. To linuksowy
odpowiednik aplikacji na macOS opartej na tych samych regułach; obie używają tych samych poleceń.

<p align="center"><img src="../.github/devices.png" width="560" alt="Dwie małe klawiatury makr USB: sześć klawiszy i pokrętło, dwanaście klawiszy i dwa pokrętła"></p>

| Klawiatura | Układ | Odczyt | Opóźnienie | Podświetlenie | Sprawdzono |
|---|---|---|---|---|---|
| `1189:8890` | ustawiasz go sam — klawisze (do 12), klawisze w rzędzie, pokrętła (do 2) | nie | nie | trzy tryby | tak — 6 klawiszy i pokrętło |
| producent `1189` lub `514C`, produkt `8840` · `8842` · `8830`–`8833` · `8850` · `8851`, nowsze oprogramowanie sprzętowe | według tego, co podaje klawiatura — 26 układów | od razu po podłączeniu | przed każdym naciśnięciem | tryb i kolor dla każdego z klawiszy 1–16 | tak — `514C:8850`, 12 klawiszy i 2 pokrętła |
| te same, starsze oprogramowanie sprzętowe | według tego, co podaje klawiatura | od razu po podłączeniu | jedno na klawisz | kolor i tryb | nie |
| te same, niepodające swojego typu | wybierasz go sam — 26 układów | nie | nie | kolor i tryb | nie |

`1189:8890` to klawiatura, z którą współpracuje windowsowe narzędzie konfiguracyjne producenta „MINI KeyBoard”;
pozostałe to te, których szuka wieloplatformowa aplikacja producenta „MINI_KEYBOARD”. Aplikacja korzysta z poleceń obu
narzędzi. Większość klawiatur drugiego rodzaju podaje, ile ma klawiszy i pokręteł oraz jakie ma oprogramowanie
sprzętowe, więc aplikacja rysuje taki sam układ, jaki narysowałaby aplikacja producenta; dla klawiatury, która tego
nie podaje, używa tego z tych układów, który wybierzesz. Aplikacja producenta nie zna klawiatury `1189:8890`, a
narzędzie przeznaczone dla tej klawiatury nie rysuje żadnego kształtu, więc jej rzeczywisty kształt nie jest znany.
Dlatego to ty podajesz, ile ma klawiszy i pokręteł oraz ile klawiszy jest w rzędzie, a aplikacja rysuje je dokładnie
tak, w równym układzie.

Aplikacja jest dostępna w 22 językach — angielskim, koreańskim, japońskim, chińskim (uproszczonym i tradycyjnym),
niemieckim, hiszpańskim (Hiszpania i Ameryka Łacińska), francuskim, włoskim, niderlandzkim, portugalskim (Brazylia i
Portugalia), polskim, rosyjskim, szwedzkim, tureckim, indonezyjskim, wietnamskim, tajskim, hindi i arabskim — i używa
języka ustawionego w środowisku graficznym. W pozostałych językach wyświetla się po angielsku.

Kod źródłowy w tym repozytorium jest objęty licencją MIT. Ikona aplikacji — ta w `data/icons/` i obraz na górze — jest
objęta licencją CC BY-SA 4.0 ([`LICENSES/CC-BY-SA-4.0.txt`](../LICENSES/CC-BY-SA-4.0.txt)).

## macOS, Windows, Linux i przeglądarka

MINIKeyboard ma cztery wydania zbudowane według tych samych zasad — te same polecenia, te same 22 języki. Trzy aplikacje obsługują te same klawiatury, a wydanie webowe, działające w przeglądarce, wszystkie oprócz `1189:8890`.

| Repozytorium | GitHub |
|---|---|
| **MINIKeyboardApple**<br><img alt="macOS 14+" src="https://img.shields.io/badge/macOS-14%2B-0A84FF?logo=apple&logoColor=white"> <img alt="Universal: Apple Silicon + Intel" src="https://img.shields.io/badge/Universal-Apple%20Silicon%20%2B%20Intel-5E5CE6"> <img alt="Swift 6" src="https://img.shields.io/badge/Swift-6-F05138?logo=swift&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardApple](https://github.com/hobbyworker/MINIKeyboardApple) |
| **MINIKeyboardWin**<br><img alt="Windows 10 (2004)+ · 11" src="https://img.shields.io/badge/Windows-10%20(2004)%2B%20·%2011-0078D4?logo=windows&logoColor=white"> <img alt="x64 · ARM64" src="https://img.shields.io/badge/x64%20·%20ARM64-5E5CE6"> <img alt=".NET 10 · WinUI 3" src="https://img.shields.io/badge/.NET%2010-WinUI%203-512BD4?logo=dotnet&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardWin](https://github.com/hobbyworker/MINIKeyboardWin) |
| **MINIKeyboardLinux**<br><img alt="Linux" src="https://img.shields.io/badge/Linux-GTK%204%20·%20libadwaita-4A86CF?logo=linux&logoColor=white"> <img alt="Flatpak: x86_64 · aarch64" src="https://img.shields.io/badge/Flatpak-x86__64%20·%20aarch64-4A90D9?logo=flatpak&logoColor=white"> <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardLinux](https://github.com/hobbyworker/MINIKeyboardLinux) |
| **MINIKeyboardWeb**<br><img alt="Chrome · Edge" src="https://img.shields.io/badge/Chrome%20·%20Edge-WebHID-4285F4?logo=googlechrome&logoColor=white"> <img alt="Windows · macOS · Linux" src="https://img.shields.io/badge/Windows%20·%20macOS%20·%20Linux-5E5CE6"> <img alt="TypeScript · Svelte 5" src="https://img.shields.io/badge/TypeScript-Svelte%205-3178C6?logo=typescript&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardWeb](https://github.com/hobbyworker/MINIKeyboardWeb) |

## Pobieranie

Otwórz plik [me.hobbyworker.MINIKeyboard.flatpakref](https://mini-kb.hobbyworker.me/updates/linux/me.hobbyworker.MINIKeyboard.flatpakref) w centrum
oprogramowania albo wpisz:

```sh
flatpak install --user https://mini-kb.hobbyworker.me/updates/linux/me.hobbyworker.MINIKeyboard.flatpakref
```

Zostanie dodane repozytorium Flatpak aplikacji, a przy pierwszej instalacji z serwisu Flathub zostanie pobrane też
środowisko uruchomieniowe GNOME. Od tej pory nowe wersje dostarcza centrum oprogramowania — albo polecenie
`flatpak update`. Twoje ustawienia zostają zachowane.

Każda wersja jest też dostępna na stronie [Releases](https://github.com/hobbyworker/MINIKeyboardLinux/releases) jako
pakiet Flatpak — `MINIKeyboard-<wersja>-x86_64.flatpak` dla procesorów Intel i AMD, `-aarch64.flatpak` dla procesorów
ARM. Przydaje się on na komputerze bez dostępu do internetu albo wtedy, gdy potrzebujesz konkretnej wersji. Pakiet
instaluje się poleceniem `flatpak install --user <plik>`, a potem otrzymuje uaktualnienia z tego samego repozytorium.

## Dostęp aplikacji do klawiatury

Linux pozwala aplikacji otworzyć urządzenie USB tylko wtedy, gdy reguła udev udostępnia je zalogowanemu użytkownikowi,
a Flatpak nie może zainstalować takiej reguły. Gdy za pierwszym razem aplikacja poinformuje, że potrzebuje dostępu,
**Jak zezwolić…** pokaże polecenia zapisujące regułę wraz z przyciskiem do ich skopiowania. Uruchom je raz w
terminalu, a potem podłącz klawiaturę ponownie. W sklonowanym repozytorium ta sama reguła znajduje się w pliku
[`data/60-minikeyboard.rules`](../data/60-minikeyboard.rules).

```sh
sudo install -m 644 data/60-minikeyboard.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

- Klawiatura `1189:8890` jest zapisywana bezpośrednio przez USB (libusb): jej interfejs konfiguracyjny ma tylko punkt
  końcowy OUT, więc nie przejmuje go żaden sterownik.
- Pozostałe klawiatury są zapisywane przez urządzenie hidraw ich pierwszego interfejsu USB, tak jak robi to aplikacja
  producenta. W tym czasie klawiatura nadal normalnie pisze.

## Budowanie

```sh
make build    # target/release/minikeyboard, dla PREFIX (jeśli nie podano, /usr/local)
make install  # po make build: program, tłumaczenia, plik desktop, metainfo, ikony i licencje do DESTDIR/PREFIX
make test     # testy wszystkich crate’ów — nie otwiera się żadne okno i żadna klawiatura nie jest ruszana
make check    # rustfmt i clippy, ostrzeżenia są błędami
make run      # kompilacja Debug z tłumaczeniami
```

Potrzebne są Rust 1.88 lub nowszy oraz pliki deweloperskie GTK 4, libadwaita 1.7 lub nowszej, libsoup 3 i libusb 1.0 —
w Debianie i Ubuntu `libgtk-4-dev libadwaita-1-dev libsoup-3.0-dev libusb-1.0-0-dev`, w Fedorze
`gtk4-devel libadwaita-devel libsoup3-devel libusb1-devel`. Do tłumaczeń potrzebny jest `msgfmt` z gettext.

Identyfikator (`me.hobbyworker.MINIKeyboard`), nazwa i linki należą do samej aplikacji i zgadzają się z plikiem
desktop, plikiem metainfo i ikonami w `data/`. Fork podaje własne w czasie budowania: `MINIKEYBOARD_APP_ID` (to także
nazwa ikony), `MINIKEYBOARD_APP_NAME`, `MINIKEYBOARD_COPYRIGHT`, `MINIKEYBOARD_WEBSITE` i `MINIKEYBOARD_ISSUE_URL`.
Miejsce tłumaczeń `make build` ustala na podstawie `PREFIX`, a zmienna `MINIKEYBOARD_LOCALE_DIR` podana przy
uruchomieniu je zastępuje — przy wypróbowywaniu kompilacji.

Aplikacja może też sama informować o nowych wersjach: kompilacja z podaną zmienną `MINIKEYBOARD_UPDATE_FEED`
odczytuje ten kanał RSS przy uruchomieniu i raz dziennie — chyba że w Preferencjach wyłączono
**Sprawdzaj uaktualnienia automatycznie** — a także po wybraniu **Sprawdź uaktualnienia…**, po czym wyświetla baner
prowadzący do strony pobierania nowej wersji. Rozpowszechniane kompilacje aplikacji z tego nie korzystają —
uaktualnienia dostarcza im Flatpak — więc nie mają ani tej pozycji menu, ani tego ustawienia.

Własne kompilacje aplikacji mają też **Preferencje ▸ Wesprzyj** — Postaw mi kawę i Udostępnij — oraz otwierający tę
stronę przycisk ♥ między przyciskiem Zachowaj a menu; ukrywa go opcja **Pokazuj przycisk Wesprzyj** na tej samej
stronie. Daje je funkcja `sponsor` (`make build FEATURES=sponsor`) z SupportKit for GTK w `vendor/supportkit`; linki to
`MINIKEYBOARD_GITHUB_SPONSORS`, `MINIKEYBOARD_KOFI` i `MINIKEYBOARD_SHARE_SITE`. Kompilacja bez tej funkcji nie ma nic z
tego.

Podmenu **Symulator** pozwala wypróbować aplikację bez danej klawiatury: wybierz `1189:8890`, układ z nowszym
oprogramowaniem sprzętowym albo klawiaturę, która nie podaje swojego typu, a aplikacja zachowa się tak, jakby klawiatura
była podłączona — z tymi samymi poleceniami, bez wysyłania czegokolwiek przez USB. Gdy symulator jest w użyciu, mówi o tym
pomarańczowy pasek u góry okna, a **Wróć do klawiatury przez USB** przywraca prawdziwą klawiaturę. Kompilacje Debug
oferują każdy rodzaj (pozostałe ID raportu `1189:8890`, starsze oprogramowanie sprzętowe), a ze zmienną
`MINIKEYBOARD_SIMULATED_KEYBOARD` (na przykład `8890-3`) aplikacja od razu uruchamia się z wybraną klawiaturą.
**Dziennik urządzenia** pokazuje wszystkie zapisane raporty i wszystkie odpowiedzi.

## Korzystanie

1. Podłącz klawiaturę przez USB. Aplikacja ją znajduje, a klawiaturę drugiego rodzaju pyta, czym jest; taką, która
   odpowie, od razu odczytuje.
2. Dla klawiatury, która nie podaje swojego kształtu, przy pierwszym podłączeniu wybierasz układ — jeden z układów
   aplikacji producenta, a dla `1189:8890` liczbę klawiszy, klawiszy w rzędzie i pokręteł — oraz to, jak leży przed
   tobą. Aplikacja zapamiętuje oba ustawienia dla danego ID USB. Później zmienisz je poleceniami **Kształt…** i
   **Obróć** (Ctrl+T). Klawiaturę, która podała swój kształt, można tylko obracać.
3. Wybierz warstwę, a potem na rysunku klawiatury klawisz lub akcję pokrętła. Przeciągnij klawisz lub akcję pokrętła
   na inną, aby zamienić je miejscami. Przeciągnij z pustego miejsca, aby wybrać kilka, a potem przeciągnij jedną z
   nich, aby przenieść wszystkie.
4. Przypisz akcję:
   - **Klawisze** — przytrzymaj modyfikatory (Ctrl, Alt, Shift, Super oraz te po prawej stronie) i klikaj klawisze;
     każde kliknięcie dodaje jedno naciśnięcie. **Tylko modyfikatory** zmienia klawisz w klawisz modyfikujący.
     **QWERTY** rozmieszcza klawisze jak na pełnowymiarowej klawiaturze, a **ABC** — w grupach. Kliknąć można tylko
     klawisze, które klawiatura obsługuje.
   - **Pisz na klawiaturze**, obok **QWERTY** i **ABC** — naciskaj klawisze na własnej klawiaturze, zamiast je klikać.
     Przytrzymane modyfikatory też są dodawane, a same modyfikatory zmieniają klawisz w klawisz modyfikujący. Gdy ta
     funkcja jest włączona, skróty trafiają do klawisza, a nie do aplikacji. W Waylandzie dotyczy to też Super,
     Alt+Tab i innych skrótów środowiska graficznego — GNOME pyta za pierwszym razem, a Super+Esc mu je oddaje. W X11
     pozostają one przy środowisku.
   - **Multimedia**, **Mysz** — zastępują to, co robił klawisz.
   - **LED** — podświetlenie warstwy; w nowszym oprogramowaniu sprzętowym wybierz jeden z klawiszy 1–16, aby nadać mu
     kolor.
   - **Opóźnienie** — w oprogramowaniu sprzętowym, które zapamiętuje opóźnienia.
5. **Zachowaj** (Ctrl+S) zapisuje zmiany. **Odczytaj** (Ctrl+R) pobiera bieżące ustawienia z klawiatury, która pozwala
   je odczytać.

**Preferencje** (Ctrl+,) pozwalają wybrać język interfejsu (jeden z 22 lub język środowiska graficznego) oraz tryb
jasny lub ciemny; w kompilacji z kanałem uaktualnień na ich stronie Ogólne jest też automatyczne sprawdzanie
uaktualnień. Polecenie **O programie MINIKeyboard** pokazuje wersję i licencje open source.

**Preferencje ▸ Klawiatury** zawiera opcje każdej podłączonej kiedyś klawiatury. Klawiatury, które podają to samo,
mają je wspólne.

Opcja **Zapobiegaj powtarzaniu klawiszy po zmianie podświetlenia** (**Preferencje ▸ Klawiatury ▸ Obejścia błędów
oprogramowania układowego**) jest domyślnie włączona. Oprogramowanie układowe `1189:8890` po zachowaniu podświetlenia
bez końca powtarza pierwszy znak klawisza (oprogramowanie producenta działa tak samo), dlatego aplikacja po
podświetleniu wysyła jeszcze jedno polecenie zapisu, bez żadnego klawisza. Gdy opcja jest wyłączona, aplikacja wysyła
tylko to, co oprogramowanie producenta. Ta klawiatura zapomina też podświetlenie po odłączeniu.

W przypadku `1189:8890` opcje **F13–F24** i **Więcej klawiszy multimedialnych** dodają klawisze, których
oprogramowanie producenta nie oferuje. Przetestowano je na klawiaturze z ID raportu 3 i tam są od początku włączone.
Przy ID raportu 0 lub 2 klawiszy F13–F24 nie przetestowano i na początku są wyłączone, a pozostałych klawiszy
multimedialnych nie można dodać.

W przypadku klawiatury, która podaje swój typ, **Komunikacja** określa, jak aplikacja się z nią porozumiewa.
**Automatycznie** kieruje się podanym typem, a klawiaturę typu jeszcze nieprzetestowanego pyta na oba sposoby;
**Starszy** i **Standardowy** ustalają jeden z nich. Jeśli klawisze nie są poprawnie odczytywane lub zapisywane,
wypróbuj inną opcję. Znajdziesz to też w oknie **Informacje o klawiaturze** (ⓘ).

## Struktura

Reguły znajdują się w crate’ach, których zależności są skierowane tylko do środka — warstwa sięgająca na zewnątrz się
nie kompiluje.

```
crates/
├── domain/        klawiatury, akcje, kontrolki każdego układu i to, co mieści każda klawiatura; porty; przypadki użycia (tylko biblioteka standardowa)
├── datalayer/     polecenia każdej klawiatury i numeracja jej kontrolek; wyszukiwanie klawiatury w sysfs i zapis przez USB (libusb) lub hidraw; symulowane klawiatury
├── presentation/  modele widoków i wartości rysowane przez ekrany — geometria układów, tabele klawiszy i kolorów, reguła udev (bez toolkitu)
├── ui/            GTK 4 i libadwaita — widzi tylko presentation; powiadomienie o nowej wersji (libsoup)
└── minikeyboard/  composition root — jedyny crate, który widzi wszystkie pozostałe
po/                tłumaczenia, jeden plik na język
data/              plik desktop, metainfo i ikony oraz reguła udev
LICENSES/          licencja ikony (CC BY-SA 4.0)
```

Zero ostrzeżeń to standard. Ostrzeżenia się poprawia, a nie wyłącza.

## Ograniczenia

- Zapis sprawdzono dotąd na dwóch klawiaturach w Fedorze: `1189:8890` z sześcioma klawiszami i pokrętłem oraz
  `514C:8850` z dwunastoma klawiszami i dwoma pokrętłami, z nowszym oprogramowaniem sprzętowym, otwieraną przez
  hidraw. Pozostałe klawiatury są zapisywane tak, jak robi to aplikacja ich producenta: polecenia są bajt w bajt takie
  same jak w aplikacji na macOS i pilnują ich testy, ale żadnej z nich nie sprawdzono jeszcze na prawdziwej
  klawiaturze.
- Klawiatura `1189:8890` i klawiatury, które nie podają swojego typu, nie przekazują swoich bieżących ustawień, więc
  aplikacja pokazuje tylko to, co w niej ustawiono.
- Naraz otwarta jest jedna klawiatura. Jeśli podłączonych jest kilka, przycisk obok stanu połączenia wybiera którą;
  aplikacja otwiera ostatnio wybraną, a jeśli takiej nie ma, pierwszą znalezioną — w pierwszej kolejności `1189:8890`.
- Klawisz nie może przesuwać myszy ani przeciągać.

## Licencja

MIT — zobacz [LICENSE](../LICENSE). Ikona aplikacji: CC BY-SA 4.0 — zobacz
[LICENSES/CC-BY-SA-4.0.txt](../LICENSES/CC-BY-SA-4.0.txt).

SupportKit for GTK w `vendor/supportkit` też jest na licencji MIT; zawarte w nim logo GitHub, Ko-fi, X i Threads należą
do ich właścicieli, na warunkach z [vendor/supportkit/LICENSES](../vendor/supportkit/LICENSES).
