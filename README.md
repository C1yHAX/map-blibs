<p align="center">
  <img src="docs/assets/cover.svg" width="100%" alt="Map Blips von C1yHAX für GTA VI im Story-Modus">
</p>

<p align="center">
  <a href="https://github.com/C1yHAX/map-blibs/actions/workflows/ci.yml"><img src="https://github.com/C1yHAX/map-blibs/actions/workflows/ci.yml/badge.svg?branch=main" alt="Windows-Build und Tests"></a>
  &nbsp; <strong>Deutsch</strong> &nbsp;·&nbsp; <a href="README.en.md">English</a> &nbsp;·&nbsp; <a href="#installation">Installation</a> &nbsp;·&nbsp; <a href="docs/DEVELOPMENT.md">Selbst bauen</a> &nbsp;·&nbsp; <a href="https://github.com/C1yHAX/map-blibs/issues">Feedback</a>
</p>

<h2 align="center">Vom nächsten Minimarkt bis zum letzten Flamingo</h2>

**Map Blips** bringt feste Orte auf deine Karte in GTA VI. Lass dir nur Werkstätten und Tankstellen anzeigen oder schalte gezielt Sammelkarten, Flamingos und versteckte Orte dazu. Missionsziele und Zufallsereignisse bleiben außen vor.

> [!IMPORTANT]
> **Experimentelle Version 0.2.1** für **GTA VI 1.0.2.1** auf **Windows x64**. Du brauchst den [Menyoo-DX12-Trainer](https://github.com/joeplenty/menyoo-dx12) mit Plugin-API v5 oder v6. Nur im Story-Modus verwenden. Der Sichttest im Spiel für Farben, Fokus und Infokarten steht noch aus.

## Installation

1. Beende das Spiel. [Baue die DLL](docs/DEVELOPMENT.md#clean-build) mit dem Release-Profil.
2. Kopiere `menyoo_map_blips.dll` in den Ordner `menyooStuff\plugins\` deiner aktiven Menyoo-Installation. Ersetze eine ältere Version und behalte nur eine Kopie im Plugin-Ordner.
3. Starte den Story-Modus und öffne <kbd>F7</kbd> → **Plugins** → **Map Blips**. Aktiviere **Kartenblips anzeigen**. Lass das Spiel einige Sekunden unpausiert weiterlaufen und öffne die Karte.

**Lass „Nur Originalorte“ beim ersten Versuch aus.** Das Plugin prüft zuerst die Spielorte. Kann es einen Ort nicht verknüpfen, nutzt es nach Möglichkeit einen Ersatzmarker mit dem passenden Kartenstil. Dieser hat keine originale Infokarte. **Nur Originalorte** blendet diese Ersatzmarker aus. Für eine reine Spielansicht schaltest du außerdem die drei Zusatzebenen aus.

Wenn die Ortsdaten vorübergehend blockiert sind, prüft das Plugin sie erneut. Bis zur Bestätigung können sich Marker überlagern. Den Kartennebel entfernst du bei Bedarf separat über „Gesamte Karte aufdecken“ in Menyoo.

## Vier Ebenen, einzeln schaltbar

<img src="docs/assets/catalog.png" width="100%" alt="Punktkarten der 4.585 Katalogpositionen mit 1.670 zugeordneten Orts-IDs, 764 Ortshinweisen, 1.738 Fundorten und 413 Geheimnissen">

*Jeder farbige Punkt steht für eine Position im [Katalog](data/locations.tsv). Die vier Karten zeigen denselben Ausschnitt. Grau markiert die übrigen Ebenen.*

| Schalter | Was du auf der Karte findest |
| --- | --- |
| **Kartenblips anzeigen** | Läden, Tankstellen, Werkstätten, Sportangebote und weitere Spielorte. Für verknüpfte Orte liefert GTA VI Symbol, Farbe und verfügbare Ortsinfos. |
| **Weitere Ortshinweise** | Zusätzliche Ziele wie Haltestellen und Spielautomaten. Nutzt dieselben Kategorien wie die Spielorte. |
| **Fundorte** | Sammelkarten, Uhren, Flamingos, Street-Art und mehr. Bereits eingesammelte Objekte bleiben markiert. |
| **Geheimnisse** | Unterwasserorte, versteckte Tresore und Easter Eggs. Ein installierter Menyoo-Weltatlas kann weitere Orte ergänzen. Enthält Spoiler. |

Beim Spielstart sind alle Ebenen aus. Beim Neuladen des Plugins in derselben Spielsitzung bleibt die Auswahl erhalten. Über **Kategorien**, **Fundorte filtern** und **Geheimnisse filtern** kannst du deine Auswahl eingrenzen.

<details>
<summary><strong>Warum zeigt die Grafik 1.670 Orte, wenn das Plugin 1.746 Orts-IDs prüft?</strong></summary>

Für 1.670 IDs gibt es eine feste Position im Katalog. Weitere 76 prüft das Plugin direkt in der geladenen Spielwelt. Welche Orte tatsächlich erscheinen, hängt unter anderem von Spielfortschritt, Kartenfiltern, Zoom und freien Markerplätzen ab.

Bei Spielorten prüft Map Blips, ob der Marker zum richtigen Ort gehört. So kann das Spiel beispielsweise für **Eager Beaver Express** andere Informationen anzeigen als für die Tankstelle nebenan. Die drei Zusatzebenen verwenden eigene Koordinatenmarker. Für sie gibt es keine garantierte Infokarte.

</details>

<details>
<summary><strong>Wie lese ich den Status und was hilft bei einer vollen Karte?</strong></summary>

**Bekannt** zählt bereits entdeckte Orte und vorhandene Spielmarker. **Verknüpft** zählt zusätzlich bestätigte Zuordnungen zwischen Marker und Spielort. **Ersatzmarker** zählt die Positionsmarker der Hauptkarte. **Hinweise** zählt die aktiven Zusatzmarker. **Offen** zeigt ausstehende Aktualisierungen.

Bei „Karte voll“ schalte zuerst die Zusatzebenen aus oder reduziere die Auswahl. Fehlt ein Ort, prüfe die Kartenfilter und `menyooStuff\plugins.log`. Eine bestätigte Verknüpfung allein beweist noch keine sichtbare Infokarte.

</details>

<details>
<summary><strong>Was passiert mit meinem Spielstand? Wie entferne ich das Plugin?</strong></summary>

Das Plugin setzt den Entdeckungsstatus während einer Kartenberechnung kurz im Arbeitsspeicher und nimmt ihn anschließend zurück. Es schreibt selbst keine Spielstandsdateien. Da es interne Spielroutinen aufruft, sind Nebenwirkungen möglich. Sichere deinen Spielstand vor dem Ausprobieren.

Schalte alle Ebenen aus und warte, bis **Offen**, **Ersatzmarker** und **Hinweise** bei null stehen. Beende das Spiel und entferne nur `menyoo_map_blips.dll`. Selbst entdeckte Orte sollen erhalten bleiben.

</details>

---

Ein eigenständiges Projekt von [C1yHAX](https://github.com/C1yHAX). Danke an [joeplenty](https://github.com/joeplenty/menyoo-dx12) für das Plugin-SDK und an [jeanropke](https://jeanropke.github.io/GTAVIMap/) sowie [shyncf-source](https://github.com/shyncf-source/gta6-runtime-hashes) für die Kartendaten.

[Technik und Tests](docs/DEVELOPMENT.md) · [Datenquellen](data/SOURCES.txt) · [MIT-Lizenz](LICENSE) · [SDK-Lizenz](docs/SDK-LICENSE.txt)
