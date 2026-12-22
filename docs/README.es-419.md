<p align="center"><img src="../.github/icon.png" width="128" height="128" alt="Icono de la app"></p>

<h1 align="center">Configurador de teclados de macros para Linux</h1>

<p align="center">
  <img alt="Linux" src="https://img.shields.io/badge/Linux-GTK%204%20·%20libadwaita-4A86CF?logo=linux&logoColor=white">
  <img alt="Flatpak: x86_64 · aarch64" src="https://img.shields.io/badge/Flatpak-x86__64%20·%20aarch64-4A90D9?logo=flatpak&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white">
  <a href="../LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"></a>
</p>

<p align="center"><a href="https://mini-kb.hobbyworker.me/es-419/">Sitio web</a> · <a href="https://hobbyworker.me/es-419/projects/minikeyboard/">Blog</a> · <a href="mailto:support@hobbyworker.me">Contacto</a></p>

<p align="center"><a href="../README.md">English</a> · <a href="README.ko.md">한국어</a> · <a href="README.ar.md">العربية</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Español (Latinoamérica)</b> · <a href="README.fr.md">Français</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.it.md">Italiano</a> · <a href="README.ja.md">日本語</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.pt-PT.md">Português (Portugal)</a> · <a href="README.ru.md">Русский</a> · <a href="README.sv.md">Svenska</a> · <a href="README.th.md">ไทย</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-Hans.md">简体中文</a> · <a href="README.zh-Hant.md">繁體中文</a></p>

Una app para Linux que escribe la configuración de las teclas en pequeños teclados de macros USB. Se venden en
muchos tamaños: desde los que solo tienen un botón giratorio hasta los de 21 teclas, con hasta cuatro botones
giratorios. Para cada tecla y cada acción de un botón giratorio (girar a la izquierda, presionar, girar a la derecha),
define en las capas 1–3 pulsaciones de teclas, una tecla multimedia o una acción del mouse, y también la
iluminación del teclado. Es la versión para Linux de una app para macOS creada con las mismas reglas, y usa los
mismos comandos.

<p align="center"><img src="../.github/devices.png" width="560" alt="Dos pequeños teclados de macros USB: seis teclas y un botón giratorio, doce teclas y dos botones giratorios"></p>

| Teclado | Disposición | Lectura | Demora | Iluminación | Probado |
|---|---|---|---|---|---|
| `1189:8890` | la defines tú — teclas (hasta 12), teclas por fila, botones giratorios (hasta 2) | no | no | tres modos | sí — 6 teclas y un botón giratorio |
| fabricante `1189` o `514C`, producto `8840` · `8842` · `8830`–`8833` · `8850` · `8851`, firmware nuevo | según lo que indica el teclado — 26 disposiciones | al conectarlo | antes de cada pulsación | un modo y un color para cada una de las teclas 1–16 | sí — `514C:8850`, 12 teclas y 2 botones giratorios |
| los mismos, firmware antiguo | según lo que indica el teclado | al conectarlo | una por tecla | un color y un modo | no |
| los mismos, sin indicar su tipo | la eliges tú — 26 disposiciones | no | no | un color y un modo | no |

El `1189:8890` es el teclado con el que trabaja la herramienta de configuración para Windows del fabricante,
“MINI KeyBoard”; los demás son los que busca la app multiplataforma del fabricante, “MINI_KEYBOARD”. La app usa los
comandos de ambas herramientas. La mayoría de los teclados del segundo tipo indican cuántas teclas y botones
giratorios tienen y qué firmware usan, así que la app dibuja la misma disposición que dibujaría la app del
fabricante; si un teclado no lo indica, usa la que elijas entre esas disposiciones. La app del fabricante no conoce
el `1189:8890` y su propia herramienta no dibuja ninguna forma, así que no se sabe cuál es su forma real. Por eso,
tú indicas cuántas teclas y botones giratorios tiene y cuántas teclas hay en cada fila, y la app los dibuja tal
cual, bien ordenados.

La app está disponible en 22 idiomas: inglés, coreano, japonés, chino (simplificado y tradicional), alemán, español
(España y Latinoamérica), francés, italiano, neerlandés, portugués (Brasil y Portugal), polaco, ruso, sueco, turco,
indonesio, vietnamita, tailandés, hindi y árabe. Sigue el idioma del escritorio; en cualquier otro idioma, aparece en
inglés.

El código fuente de este repositorio tiene licencia MIT. El icono de la app —el de `data/icons/` y la imagen de
arriba— tiene licencia CC BY-SA 4.0 ([`LICENSES/CC-BY-SA-4.0.txt`](../LICENSES/CC-BY-SA-4.0.txt)).

## macOS, Windows, Linux y la web

MINIKeyboard tiene cuatro ediciones hechas con las mismas reglas: los mismos comandos y los mismos 22 idiomas. Las tres apps admiten los mismos teclados, y la edición web, que funciona en el navegador, todos menos el `1189:8890`.

| Repositorio | GitHub |
|---|---|
| **MINIKeyboardApple**<br><img alt="macOS 14+" src="https://img.shields.io/badge/macOS-14%2B-0A84FF?logo=apple&logoColor=white"> <img alt="Universal: Apple Silicon + Intel" src="https://img.shields.io/badge/Universal-Apple%20Silicon%20%2B%20Intel-5E5CE6"> <img alt="Swift 6" src="https://img.shields.io/badge/Swift-6-F05138?logo=swift&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardApple](https://github.com/hobbyworker/MINIKeyboardApple) |
| **MINIKeyboardWin**<br><img alt="Windows 10 (2004)+ · 11" src="https://img.shields.io/badge/Windows-10%20(2004)%2B%20·%2011-0078D4?logo=windows&logoColor=white"> <img alt="x64 · ARM64" src="https://img.shields.io/badge/x64%20·%20ARM64-5E5CE6"> <img alt=".NET 10 · WinUI 3" src="https://img.shields.io/badge/.NET%2010-WinUI%203-512BD4?logo=dotnet&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardWin](https://github.com/hobbyworker/MINIKeyboardWin) |
| **MINIKeyboardLinux**<br><img alt="Linux" src="https://img.shields.io/badge/Linux-GTK%204%20·%20libadwaita-4A86CF?logo=linux&logoColor=white"> <img alt="Flatpak: x86_64 · aarch64" src="https://img.shields.io/badge/Flatpak-x86__64%20·%20aarch64-4A90D9?logo=flatpak&logoColor=white"> <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardLinux](https://github.com/hobbyworker/MINIKeyboardLinux) |
| **MINIKeyboardWeb**<br><img alt="Chrome · Edge" src="https://img.shields.io/badge/Chrome%20·%20Edge-WebHID-4285F4?logo=googlechrome&logoColor=white"> <img alt="Windows · macOS · Linux" src="https://img.shields.io/badge/Windows%20·%20macOS%20·%20Linux-5E5CE6"> <img alt="TypeScript · Svelte 5" src="https://img.shields.io/badge/TypeScript-Svelte%205-3178C6?logo=typescript&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardWeb](https://github.com/hobbyworker/MINIKeyboardWeb) |

## Descarga

Abre [me.hobbyworker.MINIKeyboard.flatpakref](https://mini-kb.hobbyworker.me/updates/linux/me.hobbyworker.MINIKeyboard.flatpakref) en el centro de software o
ejecuta:

```sh
flatpak install --user https://mini-kb.hobbyworker.me/updates/linux/me.hobbyworker.MINIKeyboard.flatpakref
```

Esto agrega el repositorio Flatpak propio de la app, y la primera instalación también descarga el runtime de GNOME
desde Flathub. A partir de entonces, el centro de software —o `flatpak update`— trae las versiones nuevas. Tu
configuración se conserva.

Cada versión también está en [Releases](https://github.com/hobbyworker/MINIKeyboardLinux/releases) como paquete
Flatpak: `MINIKeyboard-<versión>-x86_64.flatpak` para Intel y AMD, y `-aarch64.flatpak` para ARM. Sirve para un PC sin
conexión a internet o cuando necesitas una versión concreta. El paquete se instala con
`flatpak install --user <archivo>` y después recibe las actualizaciones del mismo repositorio.

## Permitir que la app abra el teclado

Linux solo deja que una app abra un dispositivo USB si una regla de udev se lo asigna al usuario que inició
sesión, y un Flatpak no puede instalar esa regla. La primera vez, cuando la app te avisa de que necesita permiso de
acceso, **Cómo permitirlo…** muestra los comandos que escriben la regla y un botón para copiarlos. Ejecútalos una vez
en una terminal y vuelve a conectar el teclado. Si has clonado este repositorio, la misma regla está en
[`data/60-minikeyboard.rules`](../data/60-minikeyboard.rules):

```sh
sudo install -m 644 data/60-minikeyboard.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

- El `1189:8890` se escribe directamente por USB (libusb): su interfaz de configuración solo tiene un endpoint OUT,
  así que ningún controlador se hace cargo de ella.
- Los demás teclados se escriben a través del dispositivo hidraw de su primera interfaz USB, como hace la app del
  fabricante. Mientras tanto, puedes seguir escribiendo con el teclado como siempre.

## Compilación

```sh
make build    # target/release/minikeyboard, para PREFIX (/usr/local si no se indica)
make install  # tras make build: el programa, las traducciones, el archivo .desktop, el metainfo, los iconos y las licencias, en DESTDIR/PREFIX
make test     # pruebas de todos los crates — no se abre ninguna ventana ni se toca ningún teclado
make check    # rustfmt y clippy; las advertencias son errores
make run      # una compilación Debug con sus traducciones
```

Necesita Rust 1.88 o posterior y los archivos de desarrollo de GTK 4, libadwaita 1.7 o posterior, libsoup 3 y
libusb 1.0: en Debian y Ubuntu, `libgtk-4-dev libadwaita-1-dev libsoup-3.0-dev libusb-1.0-0-dev`; en Fedora,
`gtk4-devel libadwaita-devel libsoup3-devel libusb1-devel`. Para las traducciones hace falta `msgfmt`, de gettext.

El ID de la app (`me.hobbyworker.MINIKeyboard`), su nombre y sus enlaces son los suyos propios y coinciden con el
archivo .desktop, el metainfo y los iconos de `data/`. Un fork indica los suyos al compilar: `MINIKEYBOARD_APP_ID`
(que también es el nombre del icono), `MINIKEYBOARD_APP_NAME`, `MINIKEYBOARD_COPYRIGHT`, `MINIKEYBOARD_WEBSITE` y
`MINIKEYBOARD_ISSUE_URL`. `make build` toma de `PREFIX` el lugar donde están las traducciones, y
`MINIKEYBOARD_LOCALE_DIR` lo sustituye al ejecutar la app, para probar una compilación.

La app también puede avisar ella misma de las versiones nuevas. Una compilación con `MINIKEYBOARD_UPDATE_FEED` lee ese
feed RSS al iniciarse y una vez al día —salvo que desactives **Buscar actualizaciones automáticamente** en
Preferencias— y también al presionar **Buscar actualizaciones…**, y muestra un banner que lleva a la página de descarga
de la versión nueva. Las compilaciones propias de la app no lo usan —sus actualizaciones las trae Flatpak—, así que
no tienen ese elemento de menú ni ese ajuste.

Las compilaciones propias de la app también tienen **Preferencias ▸ Apoyar** —Invítame un café y Compartir— y, entre el
botón Guardar y el menú, un ♥ que abre esa página; **Mostrar el botón Apoyar**, en esa misma página, lo oculta. Los trae
la función `sponsor` (`make build FEATURES=sponsor`), con SupportKit for GTK en `vendor/supportkit`; los enlaces son
`MINIKEYBOARD_GITHUB_SPONSORS`, `MINIKEYBOARD_KOFI` y `MINIKEYBOARD_SHARE_SITE`. Una compilación sin la función no tiene
nada de esto.

El submenú **Simulador** permite probar la app sin el teclado en cuestión: elige un `1189:8890`, una disposición del
firmware más reciente o un teclado que no indique su tipo, y la app actúa como si estuviera conectado, con los mismos
comandos y sin enviar nada por USB. Mientras se usa, una barra naranja en la parte superior de la ventana lo indica, y
**Volver al teclado por USB** vuelve atrás. Las compilaciones Debug ofrecen todos los tipos (los otros ID de informe del
`1189:8890` y el firmware antiguo), y con `MINIKEYBOARD_SIMULATED_KEYBOARD` (por ejemplo, `8890-3`) la app arranca con
ese teclado. **Registro del dispositivo** muestra todos los informes escritos y todas las respuestas.

## Uso

1. Conecta el teclado por USB. La app lo encuentra y, si es del segundo tipo, le pregunta qué teclado es; si
   responde, lo lee enseguida.
2. Si un teclado no indica su forma, la primera vez eliges su disposición —una de las de la app del fabricante o,
   para el `1189:8890`, el número de teclas, de teclas por fila y de botones giratorios— y cómo está colocado delante
   de ti. La app recuerda ambas cosas para ese ID USB. Más adelante puedes cambiarlas con **Forma…** y **Girar**
   (Ctrl+T). Un teclado que indica su forma solo se puede girar.
3. Elige una capa y, en el dibujo del teclado, una tecla o una acción de un botón giratorio. Arrastra una tecla o una
   acción de un botón giratorio sobre otra para intercambiarlas. Arrastra desde un espacio vacío para seleccionar
   varias y, después, arrastra una de ellas para moverlas todas.
4. Asígnale una acción:
   - **Teclas** — mantén presionadas las teclas de modificación (Ctrl, Alt, Shift, Super y las de la derecha) y haz
     clic en las teclas; cada clic agrega una pulsación. **Solo modificadores** convierte la tecla en una tecla de
     modificación. **QWERTY** coloca las teclas como en un teclado completo y **ABC**, por grupos. Solo puedes hacer
     clic en las teclas que admite el teclado.
   - **Escribir con el teclado**, junto a **QWERTY** y **ABC** — presiona las teclas en tu propio teclado en lugar de
     hacer clic en ellas. Se incluyen los modificadores que mantengas presionados y, si presionas solo modificadores,
     la tecla se convierte en una tecla de modificación. Mientras esté activado, los atajos van a la tecla, no a la
     app. En Wayland también van a la tecla Super, Alt+Tab y los demás atajos del escritorio: GNOME pregunta la
     primera vez y Super+Esc se los devuelve. En X11 se los queda el escritorio.
   - **Multimedia**, **Mouse** — sustituyen lo que hacía la tecla.
   - **LED** — la iluminación de la capa. En el firmware nuevo, elige una de las teclas 1–16 para darle un color.
   - **Demora** — en el firmware que guarda las demoras.
5. **Guardar** (Ctrl+S) escribe lo que ha cambiado. **Leer** (Ctrl+R) trae la configuración actual de los teclados
   que permiten leerla.

En **Preferencias** (Ctrl+,) eliges el idioma de la interfaz (uno de los 22 o el del escritorio) y el modo claro u
oscuro. En una compilación con feed de actualizaciones, su página General incluye la búsqueda automática de
actualizaciones. En **Acerca de MINIKeyboard** ves la versión y las licencias de código abierto.

**Preferencias ▸ Teclados** tiene opciones para cada teclado que hayas conectado. Los teclados que indican lo mismo
las comparten.

En **Preferencias ▸ Teclados ▸ Soluciones para fallos del firmware**, **Evitar la repetición de teclas tras cambiar
la iluminación** está activado de forma predeterminada. El firmware del `1189:8890` repite sin parar el primer
carácter de una tecla después de guardar la iluminación (el software del fabricante hace lo mismo), así que la app
envía una orden de guardado más, sin ninguna tecla, después de la iluminación. Si lo desactivas, la app envía solo lo
mismo que el software del fabricante. Además, este teclado olvida su iluminación al desconectarlo.

En el `1189:8890`, **F13–F24** y **Más teclas multimedia** agregan teclas que el software del fabricante no ofrece.
Se han probado en un teclado con el ID de informe 3, donde están activadas desde el principio. Con el ID de informe 0
o 2, F13–F24 no se han probado y empiezan desactivadas, y las demás teclas multimedia no se pueden agregar.

En un teclado que indica su tipo, **Comunicación** define cómo habla la app con él. **Automático** sigue el tipo
indicado y pregunta de las dos maneras a un tipo que aún no se ha probado; **Antiguo** y **Estándar** fijan una de
ellas. Si las teclas no se leen o no se guardan bien, prueba otra opción. También está en **Información del teclado**
(ⓘ).

## Estructura

Las reglas están en crates cuyas dependencias apuntan solo hacia dentro: una capa que intente alcanzar algo de fuera
no compila.

```
crates/
├── domain/        teclados, acciones, los controles de cada disposición y lo que admite cada teclado; puertos; casos de uso (solo la biblioteca estándar)
├── datalayer/     los comandos de cada teclado y la numeración de sus controles; búsqueda del teclado en sysfs y escritura por USB (libusb) o hidraw; teclados simulados
├── presentation/  modelos de vista y los valores que dibujan las pantallas — la geometría de las disposiciones, tablas de teclas y colores, la regla de udev (sin toolkit)
├── ui/            GTK 4 y libadwaita — solo ve presentation; el aviso de versión nueva (libsoup)
└── minikeyboard/  la raíz de composición (composition root), el único crate que los ve todos
po/                traducciones, un archivo por idioma
data/              el archivo .desktop, el metainfo y los iconos, y la regla de udev
LICENSES/          la licencia del icono (CC BY-SA 4.0)
```

El objetivo es cero advertencias. Las advertencias se corrigen, no se desactivan.

## Limitaciones

- Hasta ahora, la escritura se ha probado en dos teclados, en Fedora: un `1189:8890` con seis teclas y un botón
  giratorio y un `514C:8850` con doce teclas y dos botones giratorios, con firmware nuevo, abierto mediante hidraw.
  Los demás teclados se escriben tal como lo hace la app de su fabricante —los comandos son los de la app para macOS,
  byte a byte, y las pruebas los fijan—, pero todavía no se ha comprobado ninguno con un teclado real.
- El `1189:8890` y los teclados que no indican su tipo no pueden informar de su configuración, así que la app solo
  muestra lo que se ha definido en ella.
- Un teclado abierto cada vez. Si hay varios conectados, el botón junto al estado de conexión elige cuál; la app abre
  el que se eligió la última vez o, si no, el primero que encuentra, empezando por un `1189:8890`.
- Una tecla no puede mover el mouse ni arrastrar.

## Licencia

MIT — consulta [LICENSE](../LICENSE). El icono de la app: CC BY-SA 4.0 — consulta
[LICENSES/CC-BY-SA-4.0.txt](../LICENSES/CC-BY-SA-4.0.txt).

SupportKit for GTK, en `vendor/supportkit`, también es MIT; los logotipos de GitHub, Ko-fi, X y Threads que contiene son
de sus dueños, con las condiciones de [vendor/supportkit/LICENSES](../vendor/supportkit/LICENSES).
