<p align="center"><img src="../.github/icon.png" width="128" height="128" alt="ऐप आइकॉन"></p>

<h1 align="center">Linux के लिए मैक्रो कीबोर्ड सेटिंग टूल</h1>

<p align="center">
  <img alt="Linux" src="https://img.shields.io/badge/Linux-GTK%204%20·%20libadwaita-4A86CF?logo=linux&logoColor=white">
  <img alt="Flatpak: x86_64 · aarch64" src="https://img.shields.io/badge/Flatpak-x86__64%20·%20aarch64-4A90D9?logo=flatpak&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white">
  <a href="../LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"></a>
</p>

<p align="center"><a href="https://mini-kb.hobbyworker.me/hi/">वेबसाइट</a> · <a href="https://hobbyworker.me/hi/projects/minikeyboard/">ब्लॉग</a> · <a href="mailto:support@hobbyworker.me">संपर्क</a></p>

<p align="center"><a href="../README.md">English</a> · <a href="README.ko.md">한국어</a> · <a href="README.ar.md">العربية</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.es-419.md">Español (Latinoamérica)</a> · <a href="README.fr.md">Français</a> · <b>हिन्दी</b> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.it.md">Italiano</a> · <a href="README.ja.md">日本語</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.pt-PT.md">Português (Portugal)</a> · <a href="README.ru.md">Русский</a> · <a href="README.sv.md">Svenska</a> · <a href="README.th.md">ไทย</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-Hans.md">简体中文</a> · <a href="README.zh-Hant.md">繁體中文</a></p>

यह एक Linux ऐप है, जो छोटे USB मैक्रो कीबोर्ड पर कीज़ की सेटिंग लिखता है — ऐसे कीबोर्ड जो सिर्फ़ एक नॉब से लेकर 21 कीज़ तक और अधिकतम चार नॉब के साथ बिकते हैं। की और नॉब की हर क्रिया (बाएँ घुमाना, दबाना, दाएँ घुमाना) के लिए यह लेयर 1–3 पर कीज़ के इनपुट, मीडिया की या माउस क्रिया सेट करता है, और कीबोर्ड की लाइटिंग भी। यह उन्हीं नियमों पर बने एक macOS ऐप का Linux संस्करण है, और वही कमांड इस्तेमाल करता है।

<p align="center"><img src="../.github/devices.png" width="560" alt="दो छोटे USB मैक्रो कीबोर्ड: छह कीज़ और एक नॉब, बारह कीज़ और दो नॉब"></p>

| कीबोर्ड | लेआउट | कीबोर्ड से पढ़ना | विलंब | लाइटिंग | जाँचा गया |
|---|---|---|---|---|---|
| `1189:8890` | आप तय करते हैं — कीज़ (12 तक), हर पंक्ति में कीज़, नॉब (2 तक) | नहीं | नहीं | तीन मोड | हाँ — 6 कीज़ और एक नॉब |
| वेंडर `1189` या `514C`, प्रोडक्ट `8840` · `8842` · `8830`–`8833` · `8850` · `8851`, नया फ़र्मवेयर | कीबोर्ड जो बताता है उसके अनुसार — 26 लेआउट | कनेक्ट होते ही | हर इनपुट से पहले | एक मोड, और कीज़ 1–16 में से हर की का रंग | हाँ — `514C:8850`, 12 कीज़ और 2 नॉब |
| वही कीबोर्ड, पुराना फ़र्मवेयर | कीबोर्ड जो बताता है उसके अनुसार | कनेक्ट होते ही | हर की के लिए एक | एक रंग और एक मोड | नहीं |
| वही कीबोर्ड, जो अपना प्रकार नहीं बताता | आप चुनते हैं — 26 लेआउट | नहीं | नहीं | एक रंग और एक मोड | नहीं |

`1189:8890` वह कीबोर्ड है जिसके साथ निर्माता का Windows टूल “MINI KeyBoard” काम करता है; बाकी कीबोर्ड वे हैं जिन्हें निर्माता का क्रॉस-प्लैटफ़ॉर्म ऐप “MINI_KEYBOARD” खोजता है। यह ऐप दोनों टूल के कमांड इस्तेमाल करता है। दूसरी तरह के ज़्यादातर कीबोर्ड बताते हैं कि उनमें कितनी कीज़ और कितने नॉब हैं और उनमें कौन-सा फ़र्मवेयर है, और ऐप वही लेआउट दिखाता है जो निर्माता का ऐप दिखाता; जो कीबोर्ड यह नहीं बताता, उसके लिए उन्हीं लेआउट में से वह लेआउट इस्तेमाल होता है जो आप चुनते हैं। निर्माता का ऐप `1189:8890` को नहीं पहचानता और उसका अपना टूल कोई आकृति नहीं दिखाता, इसलिए उसकी असली आकृति पता नहीं है: आप ऐप को बताते हैं कि उसमें कितनी कीज़ और कितने नॉब हैं और एक पंक्ति में कितनी कीज़ हैं, और ऐप उसी के अनुसार कीज़ को साफ़-सुथरे ढंग से सजाकर दिखाता है।

यह ऐप 22 भाषाओं में उपलब्ध है — अंग्रेज़ी, कोरियाई, जापानी, चीनी (सरलीकृत और पारंपरिक), जर्मन, स्पेनिश (स्पेन और लैटिन अमेरिका), फ़्रेंच, इतालवी, डच, पुर्तगाली (ब्राज़ील और पुर्तगाल), पोलिश, रूसी, स्वीडिश, तुर्की, इंडोनेशियाई, वियतनामी, थाई, हिंदी और अरबी — और डेस्कटॉप की भाषा के अनुसार चलता है। बाकी भाषाओं में ऐप अंग्रेज़ी में दिखता है।

इस रिपॉज़िटरी का सोर्स MIT लाइसेंस के तहत है। ऐप आइकॉन — `data/icons/` में मौजूद आइकॉन और सबसे ऊपर वाली तस्वीर — CC BY-SA 4.0 ([`LICENSES/CC-BY-SA-4.0.txt`](../LICENSES/CC-BY-SA-4.0.txt)) के तहत लाइसेंस किया गया है।

## macOS, Windows, Linux और वेब

MINIKeyboard के चार संस्करण हैं, जो समान नियमों पर बने हैं — वही कमांड, वही 22 भाषाएँ। तीनों ऐप एक जैसे कीबोर्ड सपोर्ट करते हैं; ब्राउज़र में चलने वाला वेब संस्करण `1189:8890` को छोड़कर बाकी सभी कीबोर्ड सपोर्ट करता है।

| रिपॉज़िटरी | GitHub |
|---|---|
| **MINIKeyboardApple**<br><img alt="macOS 14+" src="https://img.shields.io/badge/macOS-14%2B-0A84FF?logo=apple&logoColor=white"> <img alt="Universal: Apple Silicon + Intel" src="https://img.shields.io/badge/Universal-Apple%20Silicon%20%2B%20Intel-5E5CE6"> <img alt="Swift 6" src="https://img.shields.io/badge/Swift-6-F05138?logo=swift&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardApple](https://github.com/hobbyworker/MINIKeyboardApple) |
| **MINIKeyboardWin**<br><img alt="Windows 10 (2004)+ · 11" src="https://img.shields.io/badge/Windows-10%20(2004)%2B%20·%2011-0078D4?logo=windows&logoColor=white"> <img alt="x64 · ARM64" src="https://img.shields.io/badge/x64%20·%20ARM64-5E5CE6"> <img alt=".NET 10 · WinUI 3" src="https://img.shields.io/badge/.NET%2010-WinUI%203-512BD4?logo=dotnet&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardWin](https://github.com/hobbyworker/MINIKeyboardWin) |
| **MINIKeyboardLinux**<br><img alt="Linux" src="https://img.shields.io/badge/Linux-GTK%204%20·%20libadwaita-4A86CF?logo=linux&logoColor=white"> <img alt="Flatpak: x86_64 · aarch64" src="https://img.shields.io/badge/Flatpak-x86__64%20·%20aarch64-4A90D9?logo=flatpak&logoColor=white"> <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardLinux](https://github.com/hobbyworker/MINIKeyboardLinux) |
| **MINIKeyboardWeb**<br><img alt="Chrome · Edge" src="https://img.shields.io/badge/Chrome%20·%20Edge-WebHID-4285F4?logo=googlechrome&logoColor=white"> <img alt="Windows · macOS · Linux" src="https://img.shields.io/badge/Windows%20·%20macOS%20·%20Linux-5E5CE6"> <img alt="TypeScript · Svelte 5" src="https://img.shields.io/badge/TypeScript-Svelte%205-3178C6?logo=typescript&logoColor=white"> <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-yellow"> | [github.com/hobbyworker/MINIKeyboardWeb](https://github.com/hobbyworker/MINIKeyboardWeb) |

## डाउनलोड

[me.hobbyworker.MINIKeyboard.flatpakref](https://mini-kb.hobbyworker.me/updates/linux/me.hobbyworker.MINIKeyboard.flatpakref) को अपने सॉफ़्टवेयर सेंटर में खोलें, या यह कमांड चलाएँ:

```sh
flatpak install --user https://mini-kb.hobbyworker.me/updates/linux/me.hobbyworker.MINIKeyboard.flatpakref
```

इससे ऐप की अपनी Flatpak रिपॉज़िटरी जुड़ जाती है, और पहली बार इंस्टॉल करते समय Flathub से GNOME रनटाइम भी डाउनलोड होता है। उसके बाद आपका सॉफ़्टवेयर सेंटर — या `flatpak update` — नए संस्करण लाता है। आपकी सेटिंग बनी रहती हैं।

हर संस्करण [Releases](https://github.com/hobbyworker/MINIKeyboardLinux/releases) पेज पर Flatpak बंडल के रूप में भी मिलता है — Intel और AMD के लिए `MINIKeyboard-<संस्करण>-x86_64.flatpak`, ARM के लिए `-aarch64.flatpak` — बिना इंटरनेट कनेक्शन वाले PC के लिए, या किसी ख़ास संस्करण के लिए। बंडल `flatpak install --user <फ़ाइल>` से इंस्टॉल होता है और उसके बाद उसी रिपॉज़िटरी से अपडेट लेता है।

## ऐप को कीबोर्ड खोलने देना

Linux किसी ऐप को USB डिवाइस तभी खोलने देता है जब कोई udev नियम वह डिवाइस साइन इन किए हुए उपयोगकर्ता को देता है, और Flatpak ऐसा नियम इंस्टॉल नहीं कर सकता। पहली बार ऐप बताता है कि उसे पहुँच की अनुमति चाहिए: **अनुमति कैसे दें…** नियम लिखने वाले कमांड दिखाता है, साथ में उन्हें कॉपी करने का एक बटन भी। इन्हें टर्मिनल में एक बार चलाएँ, फिर कीबोर्ड को दोबारा प्लग इन करें। इस रिपॉज़िटरी के क्लोन में यही नियम [`data/60-minikeyboard.rules`](../data/60-minikeyboard.rules) है:

```sh
sudo install -m 644 data/60-minikeyboard.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

- `1189:8890` पर USB के ज़रिए सीधे (libusb) लिखा जाता है: उसके कॉन्फ़िगरेशन इंटरफ़ेस में सिर्फ़ एक OUT एंडपॉइंट है, इसलिए कोई ड्राइवर उसे नहीं लेता।
- बाकी कीबोर्ड पर, निर्माता के ऐप की तरह, उनके पहले USB इंटरफ़ेस के hidraw डिवाइस के ज़रिए लिखा जाता है। इस दौरान भी कीबोर्ड से टाइपिंग चलती रहती है।

## बिल्ड करना

```sh
make build    # target/release/minikeyboard, PREFIX के लिए (न दिया जाए तो /usr/local)
make install  # make build के बाद: प्रोग्राम, अनुवाद, डेस्कटॉप फ़ाइल, metainfo, आइकॉन और लाइसेंस, DESTDIR/PREFIX में
make test     # हर crate के टेस्ट — कोई विंडो नहीं खुलती, किसी कीबोर्ड को छुआ नहीं जाता
make check    # rustfmt और clippy; चेतावनियाँ एरर मानी जाती हैं
make run      # अनुवादों के साथ एक debug बिल्ड
```

इसके लिए Rust 1.88 या उसके बाद का संस्करण और GTK 4, libadwaita 1.7 या उसके बाद का संस्करण, libsoup 3 और libusb 1.0 की डेवलपमेंट फ़ाइलें चाहिए — Debian और Ubuntu पर `libgtk-4-dev libadwaita-1-dev libsoup-3.0-dev libusb-1.0-0-dev`, Fedora पर `gtk4-devel libadwaita-devel libsoup3-devel libusb1-devel` — और अनुवादों के लिए gettext का `msgfmt`।

ऐप की ID (`me.hobbyworker.MINIKeyboard`), नाम और लिंक उसके अपने हैं और `data/` में मौजूद डेस्कटॉप फ़ाइल, metainfo और आइकॉन से मेल खाते हैं। कोई फ़ोर्क बिल्ड के समय अपने मान देता है: `MINIKEYBOARD_APP_ID` (यही आइकॉन का नाम भी है), `MINIKEYBOARD_APP_NAME`, `MINIKEYBOARD_COPYRIGHT`, `MINIKEYBOARD_WEBSITE` और `MINIKEYBOARD_ISSUE_URL`। अनुवाद कहाँ से लिए जाएँगे, यह `make build` `PREFIX` से तय करता है; रन टाइम पर दिया गया `MINIKEYBOARD_LOCALE_DIR` इसकी जगह ले लेता है, ताकि किसी बिल्ड को आज़माया जा सके।

ऐप नए संस्करणों के बारे में खुद भी बता सकता है: जिस बिल्ड को `MINIKEYBOARD_UPDATE_FEED` दिया गया हो, वह लॉन्च होने पर और दिन में एक बार उस RSS फ़ीड को पढ़ता है — जब तक “वरीयताएँ” में **अपने आप अपडेट जाँचें** बंद न किया गया हो — और **अपडेट जाँचें…** चुनने पर भी पढ़ता है, फिर एक बैनर दिखाता है जो नए संस्करण के डाउनलोड पेज पर ले जाता है। ऐप के अपने बिल्ड इसका इस्तेमाल नहीं करते — उनके अपडेट Flatpak लाता है — इसलिए उनमें न तो ऐसा मेनू आइटम है, न ऐसी सेटिंग।

ऐप के अपने बिल्ड में **वरीयताएँ ▸ सहयोग करें** भी है — “एक कॉफ़ी पिलाएँ” और “शेयर करें”। “सहेजें” बटन और मेनू के बीच का ♥ यह पेज खोलता है; इस ♥ को वहीं मौजूद **सहयोग करें बटन दिखाएँ** से छिपाया जा सकता है। ये दोनों `sponsor` फ़ीचर से आते हैं (`make build FEATURES=sponsor`), जो `vendor/supportkit` में मौजूद SupportKit for GTK का इस्तेमाल करता है; लिंक `MINIKEYBOARD_GITHUB_SPONSORS`, `MINIKEYBOARD_KOFI` और `MINIKEYBOARD_SHARE_SITE` से आते हैं। इस फ़ीचर के बिना बने बिल्ड में इसमें से कुछ भी नहीं होता।

**सिम्युलेटर** सबमेनू से आप उस कीबोर्ड के बिना भी ऐप आज़मा सकते हैं: `1189:8890`, नए फ़र्मवेयर का कोई लेआउट, या ऐसा कीबोर्ड जो अपना प्रकार नहीं बताता — इनमें से कोई चुनें, और ऐप ऐसे काम करता है मानो वह कीबोर्ड प्लग इन हो — वही कमांड, पर USB पर कुछ नहीं जाता। जब तक सिम्युलेटर इस्तेमाल में है, विंडो के ऊपर एक नारंगी पट्टी यह बताती है, और **USB से जुड़े कीबोर्ड पर वापस जाएँ** से आप वापस आ जाते हैं। Debug बिल्ड में हर प्रकार (`1189:8890` की दूसरी रिपोर्ट ID, पुराना फ़र्मवेयर) उपलब्ध है, और `MINIKEYBOARD_SIMULATED_KEYBOARD` (जैसे `8890-3`) से ऐप उसी कीबोर्ड के साथ शुरू होता है। **डिवाइस लॉग** में लिखी गई हर रिपोर्ट और मिला हर जवाब दिखता है।

## इस्तेमाल कैसे करें

1. कीबोर्ड को USB से कनेक्ट करें। ऐप उसे खोज लेता है, और दूसरी तरह के कीबोर्ड से उसका प्रकार पूछता है; जो कीबोर्ड जवाब देता है, उसे तुरंत पढ़ लिया जाता है।
2. जो कीबोर्ड अपनी आकृति नहीं बताता, उसके लिए ऐप पहली बार उसका लेआउट पूछता है — निर्माता के ऐप के लेआउट में से एक, या `1189:8890` के लिए उसकी कीज़, हर पंक्ति में कीज़ और नॉब — और यह भी कि वह आपके सामने किस दिशा में रखा है। ऐप उस USB ID के लिए दोनों बातें याद रखता है। बाद में **आकृति…** और **घुमाएँ** (Ctrl+T) से इन्हें बदला जा सकता है; जिस कीबोर्ड ने अपनी आकृति बताई है, उसे सिर्फ़ घुमाया जा सकता है।
3. कोई लेयर चुनें, फिर कीबोर्ड पर की या नॉब की क्रिया चुनें।
4. उसे एक क्रिया दें:
   - **कीज़** — मॉडिफ़ायर कीज़ (Ctrl, Alt, Shift, Super, और दाईं ओर वाली भी) दबाए रखें, फिर कीज़ पर क्लिक करें; हर क्लिक एक इनपुट जोड़ता है। **सिर्फ़ मॉडिफ़ायर कीज़** उस की को मॉडिफ़ायर की बना देता है। **QWERTY** कीज़ को फ़ुल-साइज़ कीबोर्ड की तरह सजाता है, **ABC** समूहों में; सिर्फ़ वही कीज़ क्लिक की जा सकती हैं जिन्हें कीबोर्ड स्वीकार करता है।
   - **मल्टीमीडिया**, **माउस** — की का पिछला काम हटाकर उसकी जगह ले लेते हैं।
   - **LED** — लेयर की लाइटिंग; नए फ़र्मवेयर पर कीज़ 1–16 में से कोई एक चुनकर उसे रंग दें।
   - **विलंब** — उस फ़र्मवेयर पर, जो विलंब याद रखता है।
5. **सहेजें** (Ctrl+S) बदली हुई चीज़ें कीबोर्ड पर लिखता है। **पढ़ें** (Ctrl+R) उस कीबोर्ड से, जिसे पढ़ा जा सकता है, उसकी मौजूदा सेटिंग माँगता है।

**वरीयताएँ** (Ctrl+,) में इंटरफ़ेस की भाषा (22 में से कोई एक, या डेस्कटॉप की भाषा) और लाइट या डार्क चुना जाता है; अपडेट फ़ीड वाले बिल्ड में इसके “सामान्य” पेज पर अपने आप अपडेट जाँचने का विकल्प भी होता है। **MINIKeyboard परिचय** में संस्करण और ओपन सोर्स लाइसेंस मिलते हैं।

**वरीयताएँ ▸ सामान्य ▸ फ़र्मवेयर बग से बचाव** में **लाइटिंग बदलने के बाद कीज़ का दोहराव रोकें** विकल्प है, जो डिफ़ॉल्ट रूप से चालू रहता है। लाइटिंग सहेजने के बाद `1189:8890` का फ़र्मवेयर किसी की का पहला इनपुट बिना रुके दोहराता रहता है — इसके निर्माता का सॉफ़्टवेयर भी ऐसा ही करता है — इसलिए ऐप लाइटिंग के बाद सहेजने का एक और कमांड भेजता है, जिसमें कोई की नहीं होती। यह विकल्प बंद हो, तो ऐप सिर्फ़ वही भेजता है जो निर्माता का सॉफ़्टवेयर भेजता है। यह कीबोर्ड अनप्लग होने पर अपनी लाइटिंग भी भूल जाता है।

## संरचना

नियम crate में हैं, जिनकी निर्भरताएँ अंदर की ओर जाती हैं — बाहर की ओर पहुँचने वाली लेयर कंपाइल नहीं होती।

```
crates/
├── domain/        कीबोर्ड, क्रियाएँ, हर लेआउट के कंट्रोल और हर कीबोर्ड क्या-क्या रख सकता है; पोर्ट; यूज़ केस (सिर्फ़ स्टैंडर्ड लाइब्रेरी)
├── datalayer/     हर कीबोर्ड के कमांड और उसके कंट्रोल के नंबर; sysfs में कीबोर्ड खोजना और USB (libusb) या hidraw से लिखना; सिम्युलेटर कीबोर्ड
├── presentation/  व्यू मॉडल और स्क्रीन पर दिखने वाले मान — लेआउट की ज्यामिति, की और रंग की तालिकाएँ, udev नियम (कोई टूलकिट नहीं)
├── ui/            GTK 4 और libadwaita — सिर्फ़ presentation को देखता है; नए संस्करण की सूचना (libsoup)
└── minikeyboard/  कंपोज़िशन रूट: सबको देखने वाला इकलौता crate
po/                अनुवाद, हर भाषा के लिए एक फ़ाइल
data/              डेस्कटॉप फ़ाइल, metainfo और आइकॉन, और udev नियम
LICENSES/          आइकॉन का लाइसेंस (CC BY-SA 4.0)
```

शून्य चेतावनी ही मानक है। चेतावनियों को बंद नहीं किया जाता, ठीक किया जाता है।

## सीमाएँ

- अब तक कीबोर्ड पर लिखना Fedora पर दो कीबोर्ड के साथ आज़माया गया है: छह कीज़ और एक नॉब वाला `1189:8890`, और नए फ़र्मवेयर वाला, बारह कीज़ और दो नॉब वाला `514C:8850`, जिसे hidraw के ज़रिए खोला गया। बाकी कीबोर्ड पर ऐप वैसे ही लिखता है जैसे उनके निर्माता का ऐप लिखता है — कमांड macOS ऐप के कमांड से बाइट-दर-बाइट मेल खाते हैं, और टेस्ट इसकी पुष्टि करते हैं — लेकिन इनमें से कोई भी कीबोर्ड अभी तक आज़माया नहीं गया है।
- `1189:8890` और अपना प्रकार न बताने वाले कीबोर्ड अपनी सेटिंग नहीं बता सकते, इसलिए ऐप सिर्फ़ वही दिखाता है जो उसमें सेट किया गया था।
- एक समय में एक ही कीबोर्ड खुलता है। कई कीबोर्ड लगे हों, तो कनेक्शन की स्थिति के बगल वाले बटन से चुनें कि कौन-सा खोलना है; ऐप पिछली बार चुना गया कीबोर्ड खोलता है, नहीं तो सबसे पहले मिला कीबोर्ड — `1189:8890` को प्राथमिकता देते हुए।
- माउस को हिलाना और ड्रैग करना उपलब्ध नहीं है।

## लाइसेंस

MIT — [LICENSE](../LICENSE) देखें। ऐप आइकॉन: CC BY-SA 4.0 — [LICENSES/CC-BY-SA-4.0.txt](../LICENSES/CC-BY-SA-4.0.txt) देखें।

`vendor/supportkit` में मौजूद SupportKit for GTK भी MIT लाइसेंस के तहत है; उसमें शामिल GitHub, Ko-fi, X और Threads के लोगो उनके मालिकों के हैं, और [vendor/supportkit/LICENSES](../vendor/supportkit/LICENSES) में दी गई शर्तों के तहत इस्तेमाल किए गए हैं।
