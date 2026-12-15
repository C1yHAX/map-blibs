<p align="center">
  <img src="docs/assets/cover.svg" width="100%" alt="Map Blips by C1yHAX for GTA VI story mode">
</p>

<p align="center">
  <a href="https://github.com/C1yHAX/map-blibs/actions/workflows/ci.yml"><img src="https://github.com/C1yHAX/map-blibs/actions/workflows/ci.yml/badge.svg?branch=main" alt="Windows build and tests"></a>
  &nbsp; <a href="README.md">Deutsch</a> &nbsp;·&nbsp; <strong>English</strong> &nbsp;·&nbsp; <a href="#installation">Installation</a> &nbsp;·&nbsp; <a href="docs/DEVELOPMENT.md">Build</a> &nbsp;·&nbsp; <a href="https://github.com/C1yHAX/map-blibs/issues">Feedback</a>
</p>

<h2 align="center">From the nearest convenience store to the last flamingo</h2>

**Map Blips** lets you choose which places appear on your GTA VI map. Keep just garages and gas stations, or add collectible cards, flamingos and hidden places. Mission targets and random events stay out of the selection.

> [!IMPORTANT]
> **Experimental build 0.2.1** for **GTA VI 1.0.2.1** on **Windows x64**. Requires the [Menyoo DX12 trainer](https://github.com/joeplenty/menyoo-dx12) with plugin API v5 or v6. Use in story mode only. Colors, focus behavior and information cards still need visual testing in the game.

## Installation

1. Exit the game. [Build the release DLL](docs/DEVELOPMENT.md#clean-build).
2. Copy `menyoo_map_blips.dll` into `menyooStuff\plugins\` in your active Menyoo installation. Replace any previous version and keep only one copy in the plugins folder.
3. Start story mode and open <kbd>F7</kbd> → **Plugins** → **Map Blips**. Select **Kartenblips anzeigen**. Let the game run unpaused for a few seconds, then open the map.

**Leave “Nur Originalorte” off on your first run.** Map Blips checks the game’s own locations first. When a link cannot be confirmed, it can show a styled coordinate marker without an original information card. Enabling **Nur Originalorte** hides these fallback markers. Leave the other three layers off as well for a native-only view.

Map Blips retries temporarily unavailable locations. Markers may overlap until the game confirms the location. Use Menyoo's separate map reveal option to remove fog. The plugin menu is in German.

## Four independent map layers

<img src="docs/assets/catalog-en.png" width="100%" alt="Four maps plotting the 4,585 catalog positions, including 1,670 linked sites, 764 extra hints, 1,738 collectibles and 413 secrets">

*Each colored point represents a position from the [catalog](data/locations.tsv). All four maps use the same scale. The gray points show the other layers.*

| Menu toggle | What it shows |
| --- | --- |
| **Kartenblips anzeigen** | Shops, gas stations, garages, sports venues and more. For linked places GTA VI supplies the icon, color and available location details. |
| **Weitere Ortshinweise** | Extra hints for places such as bus stops and arcade machines. Shares category filters with the main layer. |
| **Fundorte** | Collectible cards, watches, flamingos, street art and more. Items stay marked after collection. |
| **Geheimnisse** | Underwater locations, hidden safes and Easter eggs. A local Menyoo atlas may add more sites. Contains spoilers. |

All layers start off when the game starts. Reloading the plugin within the same game session preserves your selection. Use **Kategorien** for places, **Fundorte filtern** for collectibles and **Geheimnisse filtern** for secrets.

<details>
<summary><strong>Why are there 1,670 linked sites on the chart and 1,746 IDs in the plugin?</strong></summary>

The catalog has a fixed position for 1,670 location IDs. The plugin checks another 76 IDs directly in the loaded world. Story progress, filters, zoom and available map slots can all affect visibility.

For regular locations, Map Blips checks that the marker belongs to the right place. This lets the game distinguish **Eager Beaver Express** from the adjacent gas station. The three extra layers use separate coordinate markers and may have no information card.

</details>

<details>
<summary><strong>What does the status mean? What if the map is full?</strong></summary>

**Bekannt** counts known places and existing game markers. **Verknüpft** counts additional markers verified against their location. **Ersatzmarker** counts main-layer fallback markers. **Hinweise** counts active extra hints. **Offen** counts pending updates.

If you see “Karte voll”, turn off extra layers or select fewer categories. For missing locations, check the map filters and `menyooStuff\plugins.log`. A confirmed link alone does not establish that an information card is visible.

</details>

<details>
<summary><strong>What happens to my save? How do I uninstall?</strong></summary>

Map Blips temporarily sets the discovery flag in memory for a single map refresh and then restores it. It does not write save files itself. Calling internal game routines may have side effects. Back up your save before trying the plugin.

Turn off all layers and wait for zero pending updates, fallback markers and active hints. Exit the game and remove only `menyoo_map_blips.dll`. Locations you visited yourself should remain discovered.

</details>

---

An independent project by [C1yHAX](https://github.com/C1yHAX). Thanks to [joeplenty](https://github.com/joeplenty/menyoo-dx12) for the plugin SDK and to [jeanropke](https://jeanropke.github.io/GTAVIMap/) and [shyncf-source](https://github.com/shyncf-source/gta6-runtime-hashes) for location data.

[Development and testing](docs/DEVELOPMENT.md) · [Data sources](data/SOURCES.txt) · [MIT license](LICENSE) · [SDK license](docs/SDK-LICENSE.txt)
