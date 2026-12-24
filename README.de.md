<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/banner-de-dark.jpg">
    <img src="docs/assets/banner-de-light.jpg" alt="Ignis. Entwickle dein Spiel mit Webtechnologien. Veröffentliche es als eigenständiges Programm.">
  </picture>
</h1>

[English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md) | [简体中文](README.zh.md) | [हिन्दी](README.hi.md) | [Español](README.es.md) | [Français](README.fr.md) | **Deutsch**

Dein Coding-Agent kann heute schon ein ganzes Spiel in JavaScript schreiben. Ignis macht aus dem Spielordner ein Programm für Windows und macOS, mit eigenem Fenster, eigenem Icon und eigenen Spielständen.

<a href="docs/assets/app.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/hero.jpg"><source type="image/avif" srcset="docs/assets/app.avif"><img src="docs/assets/app.webp" width="100%" alt="Ein Windows-Desktop. Ein Doppelklick auf das Icon „Trollvei 84“, und ein Rallyespiel öffnet sich in einem eigenen Fenster: sein Name in der Titelleiste, sein Icon in der Taskleiste. Das Auto fährt durch einen nassen Herbstwald, erst im Fenster und dann auf dem ganzen Bildschirm, vom Fahrersitz und von hinten gesehen. Am Ende wird das Fenster geschlossen und der Desktop ist wieder leer."></picture></a>

<sub>[RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench) von [Matthew Abides](https://x.com/matthewabides), entstanden mit Claude Opus, hier als Windows-Programm, das mit Ignis gebaut wurde. Der Film ist eine Bildschirmaufnahme von einem gemieteten Windows-Rechner mit einer NVIDIA L40S. Ton, Wartezeiten und Teile der Fahrt sind herausgeschnitten, und ein Skript bewegt die Maus und drückt die Tasten ([Film herunterladen](https://github.com/seyoon-han/ignis/raw/main/docs/assets/app.mp4)). Das Spiel ist das Werk von Matthew Abides, nicht unseres ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)).</sub>

Ein einzelner Mensch hat dieses Spiel mit einem Coding-Agenten für den Browser gemacht und am 22. Dezember 2026 veröffentlicht. Matthew Abides [schreibt dazu](https://github.com/matthewthedude/rallybench#how-it-was-made) (von uns übersetzt):

> Alles hier hat Claude Opus gemacht, das KI-Modell von Anthropic, in Claude Code und unter der Regie von Matthew Abides: den Film, den Renderer, die Physik, den Sound, die Buchstaben des Menüs. Dahinter steckt keine Game-Engine.

Wir haben keine einzige Datei des Spiels geändert. Das Programm im Film hat `ignis build` erzeugt. Matthew Abides ist an Ignis nicht beteiligt und hat auch keine Empfehlung dafür ausgesprochen.

**[Spiel es im Browser](https://rallybenchbymatthewabides.xyz)**, auf der Seite von Matthew Abides, oder **[bau das Programm selbst](examples/rallybench/)** (Anleitung auf Englisch).

<a href="docs/assets/person-moving.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/person.jpg"><source type="image/avif" srcset="docs/assets/person-moving.avif"><img src="docs/assets/person-moving.webp" width="100%" alt="Eine digitale Frau mit kurzen dunklen Locken und Sommersprossen, in einem grauen Strickpullover, im warmen Licht eines Fensters. Sie dreht den Kopf von der Seite zu uns und blinzelt zweimal, und ihre Locken schwingen mit."></picture></a>

<sub>Ein digitaler Mensch in Bewegung, gerendert in einem Versuchs-Build unseres Browsers ([Film in 1440p herunterladen](https://github.com/seyoon-han/ignis/raw/main/docs/assets/person-moving.mp4), 7 MB). Jeder Frame ist so, wie die Seite ihn gezeichnet hat, einzeln gespeichert. Live auf einer RTX 5090 hielt die Seite nach einem kurzen Ruckler am Anfang 60 Bilder pro Sekunde bei 2560×1440. Das ist ein Experiment: Weder DLSS 5 noch die Darstellung von Haut, Augen und Haaren ist in dieser Vorschau enthalten.</sub>

> [!IMPORTANT]
> **Das hier ist eine Vorschau.** Ein Spiel zu machen und in Chrome zu spielen, ist eine Sache von Minuten. Um daraus ein Programm zu machen, brauchst du unsere Runtime, und die gibt es noch nicht zum Herunterladen: Du baust sie einmal aus dem Quellcode (etwa 100 GB Speicherplatz, 32 GB Arbeitsspeicher, mehrere Stunden). Die Runtime aktualisiert sich noch nicht selbst und warnt nicht vor Phishing-Seiten. Nimm sie also für deine Spiele und nicht als Browser für den Alltag.

Dieses Projekt wächst weiter, und wir suchen Leute, die es mit uns aufbauen wollen: [Mach mit](#mach-mit).

## Warum das Web

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/way-de-dark.svg">
  <img src="docs/assets/way-de-light.svg" alt="Eine Zeichnung. Dein Coding-Agent schreibt und spielt deinen Spielordner. Der Befehl ignis build macht daraus eine Webseite, ein Windows-Programm und ein macOS-Programm: Das funktioniert schon. Steam und der Epic Games Store sind in Arbeit. Linux und Steam Deck sind geplant.">
</picture></p>

Coding-Agenten schreiben heute schon ganze Spiele in three.js. Die großen Engines sind für Menschen gemacht, die von Hand in einem Editor arbeiten. Ein kleines Team, dessen Agent den Code schreibt, braucht das meiste davon nicht. Was so einem Team fehlt, ist das letzte Stück: ein Weg, aus dem Ordner etwas zu machen, das es veröffentlichen kann. Dafür ist Ignis da. Wir machen es für kleine und mittlere Studios und für Indie-Entwickler.

Das ist unsere Sicht, aus unserer eigenen Arbeit. Die Gründe kannst du leicht nachprüfen:

- Das ganze Spiel ist Text in einem Ordner, daneben liegen Modelle und Sounds. Ein Agent kann alles davon lesen und ändern.
- Speichere eine Datei, und das laufende Spiel lädt neu.
- Der Agent kann das Spiel starten, es ansehen, Tasten drücken und die Fehler lesen, und zwar [ganz allein](#lass-deinen-agenten-spielen).
- Die Bibliothek suchst du aus: three.js, Babylon.js, PlayCanvas, unser Kit oder gar keine.
- Ein Ordner reicht für Web, Windows und macOS. Eine zweite Codebasis gibt es nicht.
- Ignis ist kostenlos unter der BSD-Lizenz und verlangt keinen Anteil an deinem Umsatz. Dein Spiel bleibt ein gewöhnlicher Webordner, mit dem du jederzeit woanders hingehen kannst.

## In Chrome loslegen

Du brauchst [Rust](https://rustup.rs), die Compiler-Werkzeuge, nach denen es fragt, und Chrome. In einer Kopie dieses Repositorys (etwa 235 MB Download, fast alles davon ist das Rallyespiel):

```sh
cargo install --locked --path tool/build --bin ignis
ignis new my-game
ignis run my-game --browser "/Applications/Google Chrome.app"
```

Unter Windows ist der Browser `"C:\Program Files\Google\Chrome\Application\chrome.exe"`. Du bekommst eine kleine 3D-Szene, in der du herumlaufen kannst. Ändere `my-game/web/game.js`, speichere, und sie lädt neu. Fehler erscheinen im Terminal. Oder sag deinem Agenten, was er in diesem Ordner bauen soll.

Für den Schritt vom Ordner zum Programm brauchst du die Runtime. Du baust sie aus Chromium mit [unseren Patches](docs/PATCHES.md), und [`browser/build`](browser/README.md) hat dafür einen einzigen Befehl. Den ganzen Weg von einem leeren Ordner aus sind wir bisher einmal gegangen, unter Linux, mit Windows als Ziel. Das hat mit 96 Prozessor-Threads 20 Minuten gedauert. Auf einem gewöhnlichen PC musst du mit mehreren Stunden rechnen. Unter Windows selbst und auf einem Mac haben wir es noch nicht gemacht, also sag uns, wo es hakt. Danach geht es mit [deiner ersten Stunde](docs/START.md) weiter bis zum installierten Spiel.

## Lass deinen Agenten spielen

`ignis-mcp` ist ein kleiner Server für das Model Context Protocol. Damit öffnet ein Agent dein Spiel in Chrome oder in Ignis, macht Screenshots, drückt Tasten, bewegt eine per Pointer Lock gefangene Maus oder ein Gamepad, liest die Konsole und schaut in einen Frame hinein: Passes, Draw Calls, Shader. Das funktioniert schon unter Windows und macOS.

Eine echte Sitzung: Der Agent sollte aus dem Startprojekt einen ummauerten Garten am Abend machen, mit Laternen, die angehen, sobald man bei ihnen ankommt. Er schrieb den Code, öffnete das Spiel und lief mit den Tasten zur ersten Laterne. Auf seinen eigenen Screenshots sah er, dass der Abend zu hell war und dass Platten des Wegs ineinander steckten, und reparierte beides. Dann lief er zu den anderen Laternen, las `lamps 5 of 5` auf der Seite und baute mit `ignis build` ein macOS-Programm. [Das ganze Protokoll](docs/agent-session.txt) (auf Englisch).

Der Server ist aus, bis du ihn startest. Jeder Agent hat ein eigenes Token und sieht nur seine eigenen Tabs, und in ein fertiges, versiegeltes Spiel kann er nicht hineinschauen. 115 Prüfungen sind unter macOS erfolgreich und 110 unter Windows. Von 19 Angriffen durch bösartige Seiten kommt keiner durch. [So richtest du ihn ein](mcp/README.md).

## Was einem Webspiel gegenüber einem nativen Build fehlt

| Die Lücke | Was Ignis tut | Stand |
|---|---|---|
| Jeder kann die Dateien ändern | Signiert sie als ein Paket. Jeder Teil wird vor der ersten Nutzung geprüft, auch während das Spiel läuft. Lesen lassen sich die Dateien weiterhin. | ✅ Funktioniert schon |
| Ein Tab in irgendeinem Browser | Macht ein Programm mit eigenem Fenster, Icon und Namen, für Windows und macOS | ✅ Funktioniert schon |
| Spielstände sind weg, wenn der Browser aufgeräumt wird | Gibt jedem Programm einen eigenen Datenordner. Spielstände bleiben, wenn eine neue Version kommt. In 96 Fällen mit gesperrten Dateien, beschädigten Dateien und vollen Festplatten hat die Runtime keinen einzigen Spielstand gelöscht. | ✅ Funktioniert schon |
| Jeder Upload ändert das Spiel, während jemand spielt | Für Spieler, die Ignis haben: installiert das Spiel in Versionen, prüft erst die ganze Datei und kehrt zur vorigen Version zurück, wenn die neue beschädigt ist. 53 Prüfungen unter Windows und 47 unter macOS, mit echten Fenstern. | ✅ Funktioniert schon |
| Kein Hardware-Raytracing, kein Upscaler | Ergänzt beides in WebGPU: Ray Queries in deinen Shadern, und DLSS oder MetalFX hinter einem einzigen Aufruf | ✅ Funktioniert schon, [auf wenigen Karten getestet](#grafik) |
| Ein leerer Bildschirm, während Shader kompilieren | Das Kit startet mit einfacherem Licht und wechselt einmal, sobald der Rest fertig ist | ✅ Funktioniert schon |
| Kein Weg in einen Store | Schreibt den Ordner und die Skripte für einen Upload zu Steam oder Epic | 🚧 In Arbeit: [nie mit einem echten Konto ausprobiert](#stores) |
| Store-Login, Errungenschaften und Freunde fehlen | Ein kleiner Satz von JavaScript-Aufrufen für beide Stores: Login, Errungenschaften, Freunde in einen Raum einladen | 🚧 In Arbeit: [mit Attrappen getestet, noch nicht mit den echten Stores](#stores) |
| Multiplayer über einen WebSocket: Ein verlorenes Paket hält alle anderen auf | Räume für Webspiele, verschlüsselt, über UDP. Was gilt, entscheidet dein Gameserver. | 🔒 [Funktioniert in unseren Builds](#multiplayer-und-das-sicherheitsmodul), nicht öffentlich |
| Kein Anti-Cheat | Ein optionales Sicherheitsmodul: prüft das Spiel vor dem Start und während es läuft, und gibt deinem Gameserver Auskunft | 🔒 [Funktioniert in unseren Builds unter Windows](#multiplayer-und-das-sicherheitsmodul), nicht öffentlich |

✅ *Funktioniert schon*: Der Code ist hier und hat unsere Tests bestanden. Einige dieser Tests laufen bisher nur auf unseren eigenen Rechnern. Programme, installierte Spiele, Ray Queries und Upscaler brauchen die Runtime. 🔒 *Funktioniert in unseren Builds*: Es läuft dort und hat unsere Tests bestanden, ist aber nicht in der Vorschau, und der Code ist nicht öffentlich. Du kannst anfragen, ob du es ausprobieren darfst. 🚧 *In Arbeit*: Es gibt Code, aber er ist nicht in der Vorschau, oder es ist nicht belegt, dass er funktioniert.

## Warum nicht Electron?

Wenn du ein Fenster um eine Webseite brauchst oder noch diesen Monat Steam-Errungenschaften, nimm Electron. Es ist ausgereift und hat Plugins dafür.

Ignis ändert die Browser-Engine selbst. Deine Shader bekommen Ray Queries in Hardware, und DLSS oder MetalFX ist ein einziger Aufruf in WebGPU. Den Rest der Tabelle könntest du dir von Hand zusammenbauen. Hier signiert ein Befehl das Paket, gibt dem Programm einen eigenen Datenordner und sperrt die Entwicklertools, und ein Agent kann das Spiel spielen, während du es baust. Der Preis dafür ist heute, dass du die Runtime selbst baust.

## Ein eigenständiges Programm

```sh
ignis build my-game
```

Das ergibt zwei Dinge: ein Programm, das die Runtime mitbringt, und eine kleine Datei für Spieler, die Ignis schon haben. Getestet unter x64-Windows (Windows Server, die Grafik auch unter Windows 11) und auf Apple Silicon mit macOS 27.

Ein Ordner, zwei Wege: Das Rallyespiel oben auf dieser Seite ist eine [Webseite](https://rallybenchbymatthewabides.xyz) für alle, die einen Browser haben, und aus denselben Dateien ein Windows-Programm mit eigenem Fenster, eigenem Icon und eigenem Platz in der Taskleiste. [Die Schritte](examples/rallybench/). Solange jemand so ein Programm spielt, bleibt der Bildschirm an, auch wenn nur ein Gamepad benutzt wird.

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/seal-de-dark.svg">
  <img src="docs/assets/seal-de-light.svg" alt="Vier Schritte. Du signierst mit einem Schlüssel, den nur du hast. Beim Start prüft der Launcher die Runtime. Während das Spiel läuft, wird jeder Teil vor der ersten Nutzung geprüft. Wurde ein Teil verändert, beendet die Runtime das Spiel.">
</picture></p>

**Was versiegelt bedeutet.** Die Dateien des Spiels sind mit einem Schlüssel signiert, den nur du hast. Der Launcher prüft beim Start die Runtime. Die Runtime prüft jeden Teil des Spiels vor der ersten Nutzung und beendet das Spiel, wenn ein Teil verändert wurde. Es gibt keine Adressleiste, keine Entwicklertools und keine Erweiterungen. Auf jedem System haben wir 25 Startoptionen, Umgebungsvariablen und Richtlinien ausprobiert, die bei einem gewöhnlichen App-Fenster wirken. Auf ein versiegeltes Spiel hat keine davon einen Einfluss. Das Spiel erreicht nur die Server auf deiner Liste (für WebRTC gilt diese Liste nicht).

**Was es nicht bedeutet.** Deine Dateien sind nicht versteckt: Wer das Programm hat, kann sie lesen. Jeder Teil wird einmal geprüft, vor der ersten Nutzung, und der Arbeitsspeicher wird nicht geprüft. Der Computer gehört dem Spieler. Entscheide also auf deinem Server, was zählt, zum Beispiel Punkte, Geld und Gegenstände.

Ein Programm ist groß, weil es eine Browser-Engine mitbringt: etwa 600 MB auf der Festplatte unter Windows und 380 MB unter macOS. Das Windows-Programm baust du unter Windows und das macOS-Programm auf einem Mac, und beide signierst du mit deinen eigenen Zertifikaten. Ein Programm behält die Engine, mit der es gebaut wurde, bis du es neu baust. [Versionen, Spielstände und Signieren](docs/PACKAGING.md).

<img src="docs/assets/updates.png" alt="Drei Meldungsfenster: Lamp Hunt von 1 auf 2 aktualisieren? Version 23 von Field Lamp war beschädigt, Version 22 ist wieder da, mit deinen Spielständen. Broken Lamp konnte nicht starten, versuch es noch einmal.">

<sub>Was Spieler eines installierten Spiels unter Windows sehen: eine neue Version, eine Version, die sich als beschädigt herausstellt, und ein Spiel, das nicht startet. Ein eigenständiges Programm aktualisierst du selbst, oder der Store tut es.</sub>

### Muss mein Spiel euren Netzwerkcode benutzen?

Nein. `fetch`, `WebSocket` und WebRTC funktionieren wie in jedem Browser. In einem fertigen Spiel erreichen `fetch` und `WebSocket` die Server, die du in `ignis.game.json` aufführst. Für WebRTC gilt diese Liste nicht. Unsere Räume und das Sicherheitsmodul sind getrennte, optionale Teile für Spiele, die sie haben wollen.

### Kann mein Spiel Dinge aus dem Netz laden, oder muss alles drin sein?

Es kann Dinge laden. Dein Code steckt im Programm und wird geprüft. Modelle, Texturen, Musik und Daten können auch von den Servern auf deiner Liste kommen, wenn diese Server es erlauben (CORS). Was von dort kommt, prüft das Siegel nicht. Zu sehen ist nur dein Spiel: keine Adressleiste, keine Tabs, keine Entwicklertools.

Den Code des Spiels selbst von einem Server zu laden, bieten wir heute nicht an. [Was ein versiegeltes Spiel sonst noch nicht kann](docs/PACKAGING.md#what-a-sealed-game-cannot-do).

### Mit three.js

Gib `ignis build` deinen Ordner so, wie er ist. Eine Seite mit Import Map braucht keinen Bundler, und der Ordner, den Vite schreibt, funktioniert auch. Wir haben offizielle three.js-Beispiele (Release 181) verpackt, ohne eine Zeile zu ändern: eins mit Addons, eins mit einem Draco-Modell, eins mit KTX2-Texturen und Meshopt-Geometrie und eins, das mit `WebGPURenderer` zeichnet. Mit einem Vite-Build und zwei weiteren Import Maps sind das sieben Seiten. Als Programme starten sie, zeichnen und behalten den Spielstand in der nächsten Version: 77 Prüfungen unter Windows, bei abgeschaltetem Netz, und 63 unter macOS.

- Zeigt die Import Map auf einen anderen Server, bricht der Build ab und sagt es dir: Häng `--fetch` an. Die Skripte werden einmal in dein Programm heruntergeladen, und von jedem wird ein Hash festgehalten. Das gilt nur für Skripte: Leg Decoder in deinen Ordner, und Modelle und Texturen auch, wenn sie nicht von einem Server auf deiner Liste kommen.
- `MeshoptDecoder.useWorkers()` und andere Worker, die aus Text erzeugt werden, funktionieren in einem versiegelten Spiel nicht. Lass diesen Aufruf weg.

Raytracing oder einen Upscaler bekommt dein Spiel nicht von allein. Du rufst sie aus deinem eigenen WebGPU-Code auf oder zeichnest mit unserem Kit. Einen Adapter für three.js [suchen wir noch](CONTRIBUTING.md#where-we-look-for-people).

### Mit einer anderen Engine

Wenn deine Engine dir den nativen Build, den du brauchst, schon liefert, bleib dabei. Ignis ist für das Spiel, das es nur fürs Web gibt, und für das nächste.

| Engine | Web-Exporte, die wir verpackt haben |
|---|---|
| Unity | Ohne Kompression, Gzip, Gzip mit Fallback, Brotli, PWA-Vorlage, WebGPU |
| Godot 4 | Mit Threads, ohne Threads, PWA |
| three.js, PlayCanvas | Vite |
| Babylon.js | webpack |

Diese zwölf gingen durch `ignis build`. Für die Unity-Varianten Gzip, Brotli, PWA und WebGPU haben wir vorher ein paar Zeilen eines öffentlichen Exports geändert; die anderen brauchten keinen weiteren Schritt. Als Programme starten sie, zeichnen, speichern und behalten den Spielstand in der nächsten Version: 142 Prüfungen unter Windows, bei abgeschaltetem Netz, und 118 unter macOS. Als gewöhnliche Seiten liefen 45 öffentliche Demos von zehn Engines auf beiden Systemen in der Runtime. Nicht getestet: Unreal Engine, Construct und ein echtes Gamepad in diesen Exporten.

## Stores

`ignis build my-game --channel steam` schreibt den Upload-Ordner, `app_build.vdf` und die Depot-Skripte, so eingestellt, dass ein erster Lauf nichts hochlädt. Mit einem echten Steam-Konto haben wir es nicht ausprobiert. Wenn du dort eine App hast und es mit uns ausprobieren würdest, [sag uns Bescheid](CONTRIBUTING.md#game-developers). Für andere Stores hast du unter Windows einen gewöhnlichen Ordner und unter macOS eine `.app`.

**Steam und Epic, in Arbeit.** Für alles rund um den Store hat dein Spiel ein einziges Modul: wer spielt (ein Ticket, das dein Server prüft), Errungenschaften, die Sprache, Freunde in einen Raum einladen. Dieselben Codezeilen funktionieren in beiden Stores, und auf einer Website sagt das Modul einfach, dass es keinen Store gibt. Die Bibliothek des Stores läuft in einem kleinen eigenen Prozess, ein Absturz dort beendet das Spiel also nicht. All das hat unsere Tests unter Windows und macOS bestanden, mit Attrappen, die wir anstelle der Store-Bibliotheken geschrieben haben. Ein echter Store hat es noch nicht gesehen. Das Overlay wird nicht über das Spiel gezeichnet. Was ein Store von dir verlangt, die Aufrufe und der Upload: [docs/STORES.md](docs/STORES.md) (auf Englisch).

## Multiplayer und das Sicherheitsmodul

Beide laufen heute in unseren eigenen Builds von Ignis, keins davon ist in der Vorschau. Ihr Code ist nicht öffentlich, weil Einzelheiten denen helfen würden, die Spiele angreifen. Wir geben sie zuerst an einige ausgewählte Studios. Wenn du eins davon ausprobieren willst, [füll dieses Formular aus](../../issues/new?template=modules.yml) (auf Englisch).

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/play-de-dark.svg">
  <img src="docs/assets/play-de-light.svg" alt="Spieler unter Windows und macOS sprechen über verschlüsseltes UDP mit deinem Gameserver, ein Spieler im Browser über WebSocket. Der Server erfährt, was jeder gedrückt hat, entscheidet, was passiert, und sagt es allen. Das Sicherheitsmodul, ein optionaler Teil, gibt dem Server eine signierte Auskunft über einen Spieler.">
</picture></p>

**Multiplayer.** Räume für Webspiele, unter Windows und macOS. Die Seiten schicken, was der Spieler gedrückt hat, und dein Gameserver entscheidet, was passiert. Ein Startprojekt in TypeScript zeigt, wie das geht. In Ignis läuft der Datenverkehr als verschlüsseltes UDP, in anderen Browsern spielt derselbe Spielcode über WebSocket. Wir haben die Engine allein in einem emulierten Netz getestet, mit 200 bewegten Objekten und mit 25 ms Verzögerung und 5 % verlorenen Paketen auf jeder Hälfte des Wegs: 99 von 100 Positionen waren höchstens 119 ms alt. Mit 200 Test-Clients in einem Raum waren etwa 9 s nach einem Neustart des Servers alle wieder verbunden. Was noch kommt: Logins in fertigen Spielen, die heute nur einem Server beitreten können, der für alle offen ist, und echte Spieler an echten Internetleitungen.

**Sicherheitsmodul (Anti-Cheat).** Es prüft vor dem Start jede Datei des Programms, überwacht das laufende Spiel auf veränderten Code und fremde Programme und gibt deinem Gameserver eine signierte Auskunft über einen Spieler, der sich verbindet. Unter Windows kann es außerdem mit dem Sicherheitschip des PCs nachweisen, wie der PC gestartet wurde. Wenn das Spiel geschlossen ist, läuft nichts davon weiter. Auf dem einen Windows-11-PC, auf dem wir gemessen haben, mit einem Testserver auf demselben PC, startet ein Spiel 0.3 bis 0.4 s später, das Modul braucht weniger als ein halbes Prozent eines Prozessorkerns, und bei 100 normalen Starts wurde kein ehrlicher Spieler abgewiesen. Am 24. Dezember hat ein neuer Test aber einen Fehler gefunden: In manchen Situationen wird das Spiel eines ehrlichen Spielers nach etwa 30 Sekunden beendet; die Korrektur wird gerade getestet. Unter macOS ist es noch nicht mit dem Browser verbunden. Kein Programm auf dem Computer eines Spielers kann jeden Cheater aufhalten, und wer die volle Kontrolle über den eigenen PC hat, kommt auch an diesem noch vorbei: Was zählt, muss auf dem Server des Spiels entschieden werden.

[Was beide Teile tun, wie wir gemessen haben und was noch fehlt](docs/MODULES.md).

Außer diesen beiden Teilen ist hier alles offen, und dein Spiel läuft auch ohne sie. Das Sicherheitsmodul entwickeln wir mit ausgewählten Leuten.

Für die Sicherheitsarbeit wollen wir die auf Sicherheit spezialisierten Modelle von OpenAI und Anthropic einsetzen. Das ist unser Plan, keine der beiden Firmen ist an dem Projekt beteiligt. Wir suchen Leute mit Erfahrung in der Abwehr von Angriffen. Wenn du darin gut bist, würden wir uns freuen, von dir zu hören: [so machst du mit](CONTRIBUTING.md#the-private-security-work).

## Grafik

<img src="docs/assets/room.jpg" alt="Ein sonniges Zimmer: eine Marmorbüste, Bücher, eine Kamera, eine Brille und eine Schale mit Obst auf einem Holztisch">

<sub>Path Tracing mit dem Kit in einem unveränderten Chrome 159 auf einem Mac. Modelle, Texturen und Himmel: Poly Haven.</sub>

Das Kit besteht aus JavaScript-Modulen und Shadern: kein Build-Schritt, keine Abhängigkeiten. Du musst es nicht benutzen.

```js
import { createKit, quat } from './kit/index.js';
const kit = await createKit({ canvas, quality: 'auto' });  // schaut sich Browser und Karte an
const world = await kit.load('level.glb');                 // glTF 2.0
const crate = world.add('crate', { rotation: quat.fromAxisAngle([0, 1, 0], 1), scale: 1.2 });
kit.sky = { hdr: 'sky.hdr', sun: { direction: [-0.5, -0.6, -0.4], strength: 1 } };
kit.camera.set({ position: [0, 1.7, 5], target: [0, 1, 0], fov: 60 });
function tick(t) {
  crate.position = [Math.sin(t / 1000), 0, 2]; kit.frame(1 / 60); requestAnimationFrame(tick);
}
requestAnimationFrame(tick);
```

Ray Queries in Hardware und die Upscaler gibt es nur in der Runtime, und nur für Spiele. Ohne sie nimmt das Kit andere Wege, deshalb laufen dieselben Dateien auch in einem Browser, der WebGPU hat. Getestet haben wir das Kit in Chrome 159. Safari, Edge und Firefox sind [offene Aufgaben](CONTRIBUTING.md#first-tasks).

| Technik | Wo | Stand |
|---|---|---|
| Ray Queries für deine eigenen WGSL-Shader | Runtime, Windows und macOS | ✅ Funktioniert schon |
| DLSS Super Resolution und Ray Reconstruction (SDK 310.9.16) | Runtime, NVIDIA RTX unter Windows | ✅ Funktioniert schon |
| MetalFX-Upscaler (ab macOS 14.4) und Denoiser (ab macOS 26), getestet unter macOS 27 | Runtime, Apple Silicon | ✅ Funktioniert schon |
| FSR 3.1.6 | Runtime, andere Karten unter Windows | 🚧 In Arbeit: läuft, ohne dass man sonst etwas installieren muss, aber nie auf einer Karte von AMD oder Intel ausprobiert |
| Licht per Path Tracing, in Compute-Shadern oder mit der Raytracing-Hardware der Karte | WebGPU, Hardware in der Runtime | ✅ Funktioniert schon |
| Licht über Distanzfelder, für Karten, die nicht genug Strahlen verfolgen können | WebGPU | ✅ Funktioniert schon |
| Rasterisierung mit Schatten von Sonne und Lampen und einem Gitter aus Light Probes | WebGPU | ✅ Funktioniert schon |
| Unser eigener Denoiser und temporaler Upscaler | WebGPU | ✅ Funktioniert schon |
| Level of Detail pro Cluster für gescannte Meshes, ausprobiert mit zwei Milliarden Dreiecken, jede Kopie mitgezählt | WebGPU | ✅ Funktioniert schon |
| Figuren mit Skinning, Blendshapes, Überblenden von Clips, Partikel, Glas, Cutouts | WebGPU | ✅ Funktioniert schon |
| Haut, Augen und Haare aus einzelnen Strands | WebGPU | 🚧 In Arbeit, nicht in der Vorschau |

Karten, die wir getestet haben: RTX 5090, L40S, Apple M5 Max und M2 Max. DLSS 5: ein Experiment, nicht in den Patches dieser Vorschau. 88 Prüfungen schicken falsche und gefährliche Aufrufe an die Ray Queries und den Upscaler: Die Seite bekommt einen Fehler, und nichts stürzt ab.

<img src="docs/assets/upscale.jpg" alt="Zweimal derselbe Tisch. Links: gezeichnet in 2560 mal 1440 mit unserem eigenen Denoiser. Rechts: gezeichnet in 1280 mal 720 und mit DLSS Ray Reconstruction neu aufgebaut.">

<sub>Eine bewegte Szene in der Runtime, auf einer RTX 5090. Links: Raytracing in 2560x1440, unser eigener Denoiser. Rechts: Raytracing in 1280x720, DLSS Ray Reconstruction.</sub>

### Menschen

Das Kit zeichnet Figuren aus glTF-Dateien: Meshes mit Skelett und Skinning, Blendshapes für das Gesicht, Animationsclips und Texturen. Es behält für jeden Vertex die vier stärksten Knochen und lehnt ein Mesh mit mehr als 512 Blendshapes ab.

**MetaHuman.** Als glTF aus der Unreal Engine oder aus Blender exportiert, besteht ein MetaHuman aus genau diesen Teilen, das Kit sollte ihn also zeichnen. Ausprobiert haben wir so einen Export noch nicht. Die Haare aus einzelnen Strands, die Logik des Gesichts-Rigs und die mehrschichtigen Materialien für Haut und Augen kommen nicht mit. Willst du die erste Person sein, die es versucht? Es ist [Aufgabe 9](CONTRIBUTING.md#first-tasks). MetaHuman ist ein Produkt von Epic Games, dieses Projekt hat keine Verbindung zu Epic.

## Läuft ein Spiel in Ignis schneller oder langsamer?

Auf einem starken PC mit einer RTX 5090 läuft ein Spiel in Ignis etwa so schnell wie in Chrome und Edge, und Edge startet am flüssigsten. Auf einem Rechner mit 8 Prozessor-Threads ruckelt ein Spiel in Ignis beim Laden viel weniger. Dieser Rechner war ein gemieteter Server mit einer L40S, kein üblicher Gaming-PC. Einen gewöhnlichen PC mit 8 Threads haben wir nicht gemessen.

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/speed-de-dark.svg">
  <img src="docs/assets/speed-de-light.svg" alt="Balken für Ignis, Chrome und Edge auf zwei Rechnern. Auf dem PC mit einer RTX 5090 sind die Bilder pro Sekunde etwa gleich, und Edge verliert am wenigsten Zeit durch Ruckeln. Auf dem Server mit 8 Threads verliert Ignis viel weniger Zeit durch Ruckeln als die beiden anderen und schafft weniger Bilder pro Sekunde, während es Shader kompiliert. Die Zahlen stehen in docs/SPEED.md.">
</picture></p>

<details>
<summary>Die Zahlen als Tabelle</summary>

| Rechner | Was | Ignis | Chrome 159 | Edge 159 | Ergebnis für Ignis |
|---|---|---|---|---|---|
| RTX 5090 | Rallyespiel, 3840×2160: Bilder pro Sekunde | 169 (168-170) | 167 (166-167) | 167 (166-167) | 1 % mehr als Chrome und Edge ² |
| RTX 5090 | Rallyespiel, 2560×1440: Bilder pro Sekunde | 282 (270-282) | 270 (266-280) | 270 (268-280) | gleich |
| RTX 5090 | Rallyespiel, 3840×2160: vom Öffnen der Seite bis zum ersten Frame, s | 7.14 (7.04-7.20) | 6.98 (6.81-7.10) | 7.43 (7.42-7.54) | gleich schnell wie Chrome, 4 % früher als Edge |
| RTX 5090 | Rallyespiel, 2560×1440: durch Ruckeln verlorene Zeit, ms | 502 (442-565) | 605 (588-662) | 384 (367-408) | 17 % weniger als Chrome, 31 % mehr als Edge |
| RTX 5090 | Rallyespiel, 3840×2160: langsamste 1 % der Frames, ms | 17.1 (15.1-20.3) | 16.9 (16.0-21.9) | 13.0 (12.0-14.4) | gleich lang wie bei Chrome, 32 % länger als bei Edge |
| L40S | Rallyespiel, 3840×2160: Bilder pro Sekunde | 112 (110-114) | 102 (101-102) | 102 (100-102) | 10 % mehr als Chrome, 11 % mehr als Edge ¹ |
| L40S | Rallyespiel, 2560×1440: Bilder pro Sekunde, während Ignis noch kompiliert | 155 (153-158) | 178 (177-183) | 173 (173-184) | 13 % weniger als Chrome, 10 % weniger als Edge |
| L40S | Rallyespiel, 3840×2160: durch Ruckeln verlorene Zeit, ms | 274 (249-299) | 1687 (919-1784) | 1788 (1002-2164) | 6.2-mal weniger als Chrome, 6.5-mal weniger als Edge |

</details>

<sub>¹ Diesen Unterschied macht der Dateiname, nicht unsere Arbeit: Als wir mit vertauschten Namen noch einmal gemessen haben, schaffte Ignis als `chrome.exe` 101 Bilder pro Sekunde, so viele wie Chrome im selben Test, und Chrome als `ignis.exe` 110. ² Ob auch diesen Unterschied der Dateiname macht, haben wir nicht getestet.</sub>

- **Warum es auf dem Server weniger ruckelt:** Ignis kompiliert Shader mit niedrigerer Priorität als die eigene Arbeit des Spiels, auf höchstens sechs Threads. Mit 8 Threads dauert das länger, und bis es fertig ist, schafft Ignis bei 2560×1440 weniger Bilder pro Sekunde.
- **Erster Frame:** Auf dem PC kommt er 0.16 s später als in Chrome (Median). Die Spannen überschneiden sich, und den Grund kennen wir noch nicht.
- **Wie wir gemessen haben:** Das Spiel ist [RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench) von Matthew Abides, die Dateien sind unverändert. Ein Skript startet den nächsten Frame, sobald der letzte fertig ist. Ein Frame hier ist also kein Frame auf dem Bildschirm. Jeder Lauf ist ein erster Start mit leeren Browser-Caches, einen zweiten Start haben wir nicht gemessen. Nachdem wir einen Teil der Zahlen gesehen hatten, haben wir die Zeilen zum Ruckeln so geändert, dass sie den ganzen Lauf zählen.
- Median (niedrigster-höchster Wert) aus 5 Läufen auf dem PC und 3 auf dem Server, bei Ignis doppelt so viele, am 24. Dezember 2026. „Gleich“ bedeutet, dass sich die Spannen überschneiden. Chrome 159.0.8154.113, Edge 159.0.4402.72 auf dem PC und 159.0.4402.78 auf dem Server, eine Ignis-Vorschau auf Chromium 159.0.8154.113.
- Das ist eine Seite im Browser, ein Spiel, zwei Rechner. Über Karten von AMD oder Intel oder über macOS sagt es nichts. Alle Zeilen, die Bedingungen und was wir dafür aufgegeben haben: [docs/SPEED.md](docs/SPEED.md).

## Was fehlt und was als Nächstes kommt

Als Nächstes, in einer Reihenfolge, die sich ändern kann:

1. Eine signierte Runtime zum Herunterladen, mit Sicherheitsupdates.
2. Ein erster echter Upload zu Steam und zu Epic, mit Login, Errungenschaften und Freunden. Das Overlay kommt danach.
3. Linux und Steam Deck.

Stellen, von denen wir wissen, dass ein fertiges Spiel dort noch unseren Namen zeigt: Unter Windows heißt seine Programmdatei `ignis.exe`, so steht es auf der Registerkarte „Details“ im Task-Manager. Auf einem Mac heißen seine Hilfsprozesse in der Aktivitätsanzeige „Ignis Helper“. Sind die Dateien eines Spiels so beschädigt, dass sich sein Name nicht lesen lässt, trägt die Meldung darüber den Titel „Ignis“.

Außerdem fehlen: Tests auf Karten von AMD und Intel, Builds, die mit echten Windows- und Apple-Zertifikaten signiert sind, Smartphones und Konsolen. Installierte Spiele aktualisieren sich unter Windows selbst. Auf einem Mac haben wir gezeigt, dass die einzelnen Teile funktionieren, aber noch nicht der ganze Weg. Viele unserer Tests sind für unsere eigenen Rechner geschrieben und noch nicht in diesem Repository.

## Mach mit

Wir sind ein kleines Team, und die Listen oben zeigen, wo wir Hilfe brauchen. Wir suchen:

- Leute, die Spiele entwickeln, ein echtes Spiel verpacken und uns sagen, was dabei kaputtgeht
- Leute, die sich mit Grafik, Chromium, Windows, macOS, Rust oder Netzwerken auskennen
- Leute, die verständlich schreiben
- Leute, die Erfahrung darin haben, Software gegen Angriffe zu schützen, für die nicht öffentliche Sicherheitsarbeit

In [CONTRIBUTING.md](CONTRIBUTING.md) stehen erste Aufgaben, für die du keinen unserer Rechner brauchst. Auch die Meldung, dass ein Spiel nicht läuft, ist ein Beitrag: [Dafür gibt es ein Formular](../../issues/new?template=game.yml).

Du hast eine Sicherheitslücke gefunden? Bitte [melde sie vertraulich](SECURITY.md).

## Wie es aufgebaut ist

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/how-de-dark.svg">
  <img src="docs/assets/how-de-light.svg" alt="Dein Coding-Agent schreibt und spielt deinen Spielordner. Das Werkzeug ignis macht daraus eine Webversion, ein installiertes Spiel und ein Programm. Das Kit steckt im Spiel, die Runtime liegt unter dem installierten Spiel und dem Programm. Multiplayer und das Sicherheitsmodul sind nicht öffentliche, optionale Teile.">
</picture></p>

| Ordner | Was es ist |
|---|---|
| [`kit/`](kit/README.md) | Das Grafik-Kit: JavaScript und WGSL |
| [`tool/`](tool/README.md) | Der Befehl `ignis` und der Launcher: Rust |
| [`mcp/`](mcp/README.md) | Der Server für Agenten: Rust |
| [`browser/`](browser/README.md) | Die Runtime: [Patches](docs/PATCHES.md) für Chromium 159 und das Build-Skript |
| [`examples/`](examples/README.md), [`tests/`](tests/README.md) | Das Rallyespiel von Matthew Abides, kleine Beispiele von uns; Seiten, die die Runtime testen |
| [`docs/`](docs/START.md) | [Erste Stunde](docs/START.md), [Grafik](docs/GRAPHICS.md), [Verpacken](docs/PACKAGING.md), [Stores](docs/STORES.md), [Patches](docs/PATCHES.md), [Geschwindigkeit](docs/SPEED.md) (alles auf Englisch) |

## Lizenz

[BSD 3-Clause](LICENSE) für unsere eigene Arbeit. Das Spiel in [`examples/rallybench/game/`](examples/rallybench/README.md) gehört Matthew Abides und behält seine eigenen Lizenzen. Die Patches ändern Chromium, das eigene Lizenzen hat. DLSS, FSR und MetalFX gehören NVIDIA, AMD und Apple und sind nicht Teil dieses Repositorys. Die ersten beiden holt das Build-Skript.
