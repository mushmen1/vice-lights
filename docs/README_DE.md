# Vice Lights

> [!NOTE]
> Inoffizielle Variante von [Vice Lights](https://github.com/corgan2222/vice-lights) von corgan2222 (MIT-Lizenz). Die ursprüngliche Mod ist ganz sein Verdienst. Meine Ergänzungen sind mit Hilfe von Claude (KI) entstanden. Was anders ist: siehe [Changelog](../CHANGELOG.md) (auf Englisch).
>
> Ein Problem mit dieser Version? [Melde es hier](https://github.com/mushmen1/vice-lights/issues), nicht bei corgan2222. Nenne bitte deine Version der Mod, deinen Runner und deine Geräte.

**Dein PC und dein Zimmer leuchten mit GTA VI.** Polizeilicht, der Himmel über Leonida, ein Herzschlag, wenn du fast tot bist.

[English](../README.md) · [Français](README_FR.md) · [Changelog](../CHANGELOG.md) · [Video mit Ton](media/tour.mp4) · **[Effekte im Browser ausprobieren](https://corgan2222.github.io/vice-lights/)** (Originalversion)

<img src="media/header.webp" width="100%" alt="Ein Schreibtisch mit PC, Tastatur und Lampen, die sich mit dem Spiel ändern: Ambilight, Audio, Explosion, Polizei, wenig Gesundheit">

<sub>Ein gerendertes Zimmer. Lampen und PC zeigen genau das, was die Mod ihnen schickt; die Bilder auf dem Monitor sind selbst gebaut, nicht aus dem Spiel.</sub>

## Ingame-Event → PC-RGB → Raumlicht

Vice Lights liest zwanzigmal pro Sekunde mit, was in GTA VI passiert, und antwortet mit Licht, an zwei Orten:

- **Dein PC:** Tastatur, Maus, Lüfter, Speicher, LED-Streifen, Monitor, PS5-Controller
- **Dein Raum:** Lampen, LED-Streifen, Deckenlicht

<img src="media/hardware-de.webp" width="100%" alt="Dein PC: Corsair iCUE, OpenRGB. Dein Raum: Home Assistant, Philips Hue. Unterstützte Hardware: Corsair, DualSense, Razer, Logitech, ROCCAT, ASUS, MSI, SteelSeries, HyperX, NZXT, Cooler Master und viele mehr">

- OpenRGB erreicht noch viele Marken mehr, etwa Gigabyte, ASRock, Lian Li, Thermaltake, EVGA und Wooting: [Liste der Geräte](https://openrgb.org/devices.html)
- Razer geht auch über Synapse (Razer Chroma), als Experiment

Nimm nur den PC, nur den Raum oder beides.

## Was diese Variante hinzufügt

- **Tastatur und Maus** einzeln wählbar für jeden Effekt
- **Fahndungssterne** auf F1 bis F6, so wie das Spiel sie zeichnet
- **Radiosender:** jeder hat ein eigenes bewegtes Bild auf der Tastatur und die Farben dieses Bildes auf der Maus, den anderen PC-Lichtern und den Lampen. Die fünf Podcasts auch
- **Songs:** eine sanfte Welle, wenn ein neuer beginnt, und F7 bis F12 zeigen, wie weit er ist
- **Nach deinem Geschmack:** wie viel Bass, Stimmen und Höhen zählen, wie schnell sich die Bilder bewegen und wie hell sie sind, für alle Sender oder für einen
- **Clubs:** Die Lichter folgen der Musik von sechs Clubs des Spiels selbst, ohne Schüsse, Stimmen oder andere Programme, und dem Ton an den Orten, die du hinzufügst
- **Effekte in Clubs:** fünf für jeden von neun Orten, etwa eine Tresortür, eine Discokugel oder Geldregen, in denen Bass, Mitten und Höhen je einen Teil bewegen. Sechs Arten für die Lampen im Raum und eine eigene Helligkeit für jedes Licht
- **„Busted“:** ein eigener Effekt, wenn du verhaftet wirst
- **Schwellen** für wenig Gesundheit, den Tacho und den Motorschaden
- **Die Effekte von OpenRGB selbst** pausieren, solange die Mod die Lichter hat, und laufen danach weiter
- **Französisch** in den Einstellungen und im Menü im Spiel

Die ganze Liste, auch was getestet wurde, steht im [Changelog](../CHANGELOG.md) (auf Englisch).

## Was du siehst

**Dein Bildschirm und dein Sound**

<table><tr>
  <td align="center"><img src="media/effect-ambilight.webp" width="380" alt="Das Zimmer wechselt mit dem Bildschirm von Abendrosa zu Meerblau"><br><b>Ambilight</b><br><sub>nimmt die Farben deines Bildschirms an</sub></td>
  <td align="center"><img src="media/effect-music.webp" width="380" alt="Die Lichter bewegen sich zur Musik"><br><b>Audio</b><br><sub>bewegt sich zu deinem Sound</sub></td>
</tr></table>

**Ingame-Events**

<table><tr>
  <td align="center"><img src="media/effect-police.webp" width="240" alt="Das Zimmer blitzt rot und blau"><br><b>Polizei</b><br><sub>mit jedem Stern schneller</sub></td>
  <td align="center"><img src="media/effect-shots.webp" width="240" alt="Das Zimmer blitzt mit jedem Schuss"><br><b>Schüsse</b><br><sub>jeder Schuss ein Blitz</sub></td>
  <td align="center"><img src="media/effect-fire.webp" width="240" alt="Flammen ziehen über jedes Licht im Zimmer"><br><b>Feuer</b><br><sub>wenn du brennst</sub></td>
</tr></table>
<table><tr>
  <td align="center"><img src="media/effect-blast.webp" width="182" alt="Das Zimmer blitzt auf und glüht orange"><br><b>Explosionen</b><br><sub>ein Blitz, der abkühlt</sub></td>
  <td align="center"><img src="media/effect-low.webp" width="182" alt="Das Zimmer pulsiert rot"><br><b>Wenig Gesundheit</b><br><sub>schlägt wie dein Herz</sub></td>
  <td align="center"><img src="media/effect-storm.webp" width="182" alt="Ein Blitz erhellt das dunkelblaue Zimmer"><br><b>Gewitter</b><br><sub>Regen und Blitze</sub></td>
  <td align="center"><img src="media/effect-water.webp" width="182" alt="Langsame blaue Wellen laufen durchs Zimmer"><br><b>Unter Wasser</b><br><sub>Wellen von Wand zu Wand</sub></td>
</tr></table>

<img src="media/pc.webp" width="330" align="right" alt="Lüfter, Speicher, Grafikkarte und Streifen eines PCs in verschiedenen Effekten">

Weitere Events:

- **Du:** Treffer, Tod, Geld, Wechsel zwischen Jason und Lucia
- **Welt:** Tageszeit, Neonnächte, Wind, Schnee
- **Fahren:** das Bild und die Farben des Radiosenders, der Boden als Tacho, große Sprünge und eine Warnung, wenn der Motor aufgibt
- **In der Luft:** Himmelblau am Fallschirm oder weit oben im Hubschrauber oder Flugzeug

Jeder Effekt hat einen eigenen Schalter, und du bestimmst, wo er spielt: Tastatur, Maus, Rest des PCs, Decke, Seiten, Boden.

<br clear="right">

## Dein Spiel in Home Assistant

**Leonida, live auf deinem Dashboard.** Auf dem Tablet an der Wand oder dem Handy in der Hand: Du siehst auf einen Blick, was läuft, wie lange du heute schon unterwegs bist und wie sehr dein PC dafür arbeitet.

<table><tr>
  <td align="center"><a href="https://github.com/corgan2222/lovelace-ps-export-bridge-card"><img src="media/ha-now-playing-de.webp" width="400" alt="Eine Dashboard-Karte: Grand Theft Auto VI läuft, Spielzeit am Stück, heute und insgesamt, dazu die Bildrate mit Verlauf"></a><br><b>Läuft gerade</b><br><sub>deine Runde, dein Tag, deine Bildrate</sub></td>
  <td align="center"><a href="https://github.com/corgan2222/lovelace-ps-export-bridge-card"><img src="media/ha-dashboard-de.webp" width="400" alt="Eine ganze Dashboard-Seite: das laufende Spiel, Live-Anzeigen für Temperatur, Prozessor, Lüfter und Grafikkarte und die Spielzeit"></a><br><b>Die ganze Seite</b><br><sub>Spiel, Live-Anzeigen und Spielzeit in einer Karte</sub></td>
</tr></table>

**Dein ganzes Spiel kommt mit.** Fahndungssterne, Gesundheit, Bargeld, Jason oder Lucia, Tempo, das Wetter über Leonida und jeder Schritt auf deinem Weg zu 100 %. Zeig es auf deinem Dashboard, oder lass dein Zuhause darauf reagieren.

- **[PS Export Bridge](https://github.com/corgan2222/ha-ps-export-bridge)** ist die kostenlose Integration, die dein Spiel in Home Assistant bringt
- **[PS Export Bridge Karten](https://github.com/corgan2222/lovelace-ps-export-bridge-card)** sind die Karten auf den Bildern. Sie sind in der Integration schon dabei: deinen PC als Gerät wählen, fertig
- **Optional, und in der Mod schon drin.** Vice Lights findet die Integration selbst und fragt vorher. Ohne dein Ja wird nichts gesendet

Du spielst auch auf einer PS5? Sie bekommt dieselben Karten.

## Einrichten

Du brauchst Windows und GTA VI auf einem PC-Runner mit VISE oder ViceHook. Diese Variante wurde auf Darner mit VISE getestet.

### 1. Mod installieren

> [!IMPORTANT]
> Für diese Variante gibt es noch keinen fertigen Download: Du musst sie [selbst bauen](../README.md#build-it) (auf Englisch). Die `.zip` auf der [Seite von corgan2222](https://github.com/corgan2222/vice-lights/releases/latest) ist die **originale** Mod, ohne die Ergänzungen oben.

- Mit `ViceLights.exe`: öffnen und neben deinem Runner auf **Installieren** klicken
- Von Hand: kopiere `ViceLights.asi` zu den Plugins deines Loaders
- Mit einem Mod-Manager wie Palm: gib ihm die `.zip`, die beim Bauen entsteht

### 2. Einstellungen öffnen

- Starte das Spiel und drück **Ende**. Wähle auf der Seite **Info** den Punkt **Einstellungen öffnen**
- Die Einstellungen öffnen sich im Browser, unter `http://127.0.0.1:47823`. Die Seite kommt aus der Mod: Nur dieser PC sieht sie, und nur solange das Spiel läuft

### 3. PC verbinden

- **Corsair:** iCUE öffnen und in den Einstellungen die SDK-Steuerung erlauben
- **Andere Marken:** [OpenRGB](https://openrgb.org) installieren. Die Mod findet und startet es
- **PS5-Controller:** anstecken oder koppeln, mehr braucht es nicht

Unter **PC-Beleuchtung** siehst du alle gefundenen Geräte. **Testen** lässt eines davon leuchten.

<img src="media/connect-pc-de.webp" width="640" alt="Die Einstellungsseite: die gefundenen Geräte des PCs, jedes mit einem Testknopf">

### 4. Raum verbinden

Geh auf **Raum** und wähle deinen Weg. Du brauchst nur einen von beiden.

**Philips Hue**

1. Klick auf **Philips Hue**, dann auf **Suchen**
2. Drück den runden Knopf auf deiner Hue-Bridge. Sie verbindet sich von selbst

<img src="media/connect-hue-de.webp" width="640" alt="Die Einstellungsseite: Eine Hue-Bridge ist gefunden, die Seite wartet auf den runden Knopf">

**Home Assistant**

1. Klick auf **Home Assistant**, dann auf **Suchen**, oder gib die Adresse ein, etwa `http://homeassistant.local:8123`
2. Klick auf **Bei Home Assistant anmelden** und melde dich auf dessen eigener Seite an. Die Mod sieht dein Passwort nie

<img src="media/connect-ha-de.webp" width="640" alt="Die Einstellungsseite: die Adresse von Home Assistant und der Knopf zum Anmelden">

**Danach, bei beiden**

3. Hake die Lampen an, die Vice Lights benutzen darf. Alle anderen lässt es in Ruhe
4. Zieh jede Lampe dorthin, wo sie in deinem Zimmer ist. Dann ist links im Spiel auch links im Zimmer

<img src="media/settings-room-de.webp" width="640" alt="Die Einstellungsseite: ein Plan des Zimmers mit fünf Lampen um den Bildschirm">

### 5. Ausprobieren

Klick unter **Effekte** neben einem Effekt auf **Testen**. Jede Änderung gilt sofort.

<img src="media/settings-effects-de.webp" width="640" alt="Die Einstellungsseite: Effekte mit Schalter, Testknopf und den Orten, an denen sie spielen">

<sub>Die Bilder der Einstellungen und des Menüs stammen aus der Originalversion.</sub>

## Mod oder ViceLights.exe?

**Die Mod allein reicht.** Sie läuft im Spiel und steuert alle Lichter. `ViceLights.exe` ist ein zusätzliches Programm mit denselben Einstellungen.

| | Nur die Mod | Mit ViceLights.exe |
|---|---|---|
| Alle Effekte an PC und Raum | ja | ja |
| Einstellungen | im Browser, solange das Spiel läuft | im eigenen Fenster, jederzeit |
| Effekte ohne Spiel ausprobieren | nein | ja, mit Rundgang |
| Installieren und aktualisieren | mit Mod-Manager oder von Hand | ein Klick |
| OpenRGB besorgen | installierst du selbst | ein Klick |
| Lampen nach einem Absturz | beim nächsten Spielstart zurück | sofort zurück |

Nimm nur die Mod, wenn du einen Mod-Manager benutzt. Nimm das Programm dazu, wenn du alles vor dem Spielen einrichten willst.

## Im Spiel

<img src="media/menu-de.webp" width="100%" alt="Das Menü von Vice Lights mit Schaltern für Equalizer, Ambilight und Helligkeit">

<sub>Das Menü, wie die Originalversion es zeichnet, über einem selbst gebauten Bild.</sub>

- **Ende** öffnet das Menü, bedienbar mit Tastatur, Maus oder Controller. Die Taste kannst du ändern
- **Ambilight** schaltest du hier ein und aus
- Die Seite **Musik** legt fest, was jedes Licht zeigt, während das Radio läuft
- Die Seite **Clubs** legt den Effekt jedes Clubs, die Lampen und die Helligkeit dort fest
- Die Seite **Sender** legt fest, wie sich die Sender bewegen und wie hell sie sind, alle zusammen oder jeder für sich

## Gut zu wissen

- Deine Lampen sind nach dem Spielen wieder so wie vorher. In der Pause und auf der Karte zeigen alle Lichter das, was zu sehen ist, wenn nichts passiert
- **Ohne Blitze** ersetzt jeden Blitz durch langsames Überblenden oder lässt ihn weg
- Enthält keine Spieldateien und ändert keine. Die Mod liest aus dem Speicher des Spiels und schreibt dort nur in einem Fall: „Nur Musik“ leitet den Ton des Radios und der Clubs durch die Mod, um ihn zu kopieren
- Kein Konto, keine Telemetrie. Ton und Bild werden nie aufgenommen
- Programme, die um die Lichter streiten, etwa Synapse oder G HUB, werden nur mit deinem Ja geschlossen und danach wieder gestartet

## Etwas leuchtet nicht?

- **Corsair:** iCUE öffnen und in den Einstellungen die SDK-Steuerung erlauben
- **Andere Marken:** OpenRGB installieren. Die Mod findet und startet es; wenn nicht, starte es mit eingeschaltetem SDK-Server
- **Lampen bleiben nach einem Absturz, wie sie waren:** das Spiel noch einmal starten oder `ViceLights.exe` einmal öffnen
- **Der Browser öffnet sich nicht:** die Adresse eintippen, die im Menü steht

## Mitwirkende und Lizenz

- [MIT](../LICENSE). Entstanden aus [Keyboard RGB for GTA VI](https://github.com/KrcBulve/gta-vi-keyboard-rgb) von KrcBulve
- Die Nummern der Podcast-Folgen stammen aus [waink-native-discord-presence](https://github.com/890uhjwg/waink-native-discord-presence) (MIT)
- Wie der Ton des Radios kopiert wird und woran man erkennt, ob ein Autoradio wirklich spielt, hat c4k3ss in [GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) (MIT) herausgefunden
- Dass ein Club einen eigenen Radiosender spielt, hat [GTA-6-Custom-Radio-Station](https://github.com/kunaiss/GTA-6-Custom-Radio-Station) (GPL-3) herausgefunden; von dessen Code ist hier nichts verwendet. Die Namen dieser Sender stammen aus den öffentlichen Listen von [openrage](https://github.com/ragetools/openrage)
- Enthält Corsairs iCUE SDK (MIT). Symbole von [Simple Icons](https://simpleicons.org) (CC0). Die Logos von Home Assistant, Philips Hue, iCUE und OpenRGB gehören ihren Inhabern
- Die Marken gehören ihren Inhabern. Keine Verbindung zu ihnen, zu Rockstar Games oder Take-Two Interactive
