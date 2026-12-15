# Building Map Blips

[Deutsch](../README.md) · [English](../README.en.md) · [Windows CI](https://github.com/C1yHAX/map-blibs/actions/workflows/ci.yml)

Use **Windows x64**, Rust 1.88 or later with the MSVC toolchain, the Visual Studio C++ build tools and 64-bit Python 3.11 or later. Cargo fetches the [Menyoo plugin SDK at 4.3.0](https://github.com/joeplenty/menyoo-dx12/tree/f2e7d770d797bb6cb265fe900a51a81b472d6460/crates/menyoo-plugin-sdk) at a pinned revision. The game and the trainer are only needed for integration checks and actual play.

## Clean build

```powershell
git clone https://github.com/C1yHAX/map-blibs.git
Set-Location map-blibs
cargo fmt --check
cargo clippy --locked --all-targets --no-deps -- -D warnings
cargo test --locked
cargo build --locked --release
python -B tests/smoke.py
```

The output is `target/release/menyoo_map_blips.dll`. The plugin and DLL keep their existing names so users can upgrade in place. The tests cover the map registry, marker ownership, state changes and cleanup. The Python harness loads the DLL against simulated API v5 and v6 hosts, including the online-only build that the plugin must reject.

## Optional checks against local game files

These read-only checks target **GTA VI 1.0.2.1**. Point the variables at your own installation. The PE check uses the Python package `pefile`. No test starts the game.

```powershell
$game = Read-Host "GTA VI directory"
$env:MENYOO_TEST_STUFF = Read-Host "Active menyooStuff directory with names.json"
$env:MENYOO_TEST_GAME = Join-Path $game 'game_scarlett_master.exe'
python -m pip install pefile
cargo test --locked local_atlas_if_requested -- --nocapture
python -B tests/smoke.py
python -B tests/check_symbols.py "$game\data.rpf"
python -B tests/check_cards.py "$game\data.rpf"
python -B tests/check_regions.py "$game\levels.rpf"
```

| What the checks cover | Reference result for 0.2.1 |
| --- | --- |
| Executable compatibility | 8 code spans for the coordinate path and 14 additional checks for location calls |
| Hint styling | 63 built-in styles and 131 distinct sprite IDs |
| Region data | All 1,029 nonzero discovery IDs in the two inspected components |
| Additional candidates | 717 keys from other sources |
| Localization | 1,146 direct names in English and German, including 820 with a matching description key |

The text check distinguishes **Eager Beaver Express** (`69FDDB54`) from **Eager Beaver Gas** (`416906E5`). A matching text key alone cannot confirm a visible card, dynamic loot values or security levels.

## How the layers work

1. [Menu callbacks](../src/lib.rs) update the requested categories. The simulation tick processes up to six location lookups per pass.
2. [Location handling](../src/game/locations.rs) validates the live entry and its parent flags. For a map refresh it temporarily sets the discovery bit in memory under the location lock. It restores the bit immediately after the synchronous call. The regular discovery event is never requested.
3. A location counts as linked only after the reverse lookup returns the same owner ID and slot. Turning off the layer requests another evaluation using the actual discovery state. Places visited in the meantime stay known.
4. The [scheduler](../src/schedule.rs) services the native and coordinate queues independently. A failed key or style is retried separately. After one second of registry unavailability, unexamined sites with a catalog position become eligible for fallback. Known, blocked, linked and outstanding native entries are excluded. If an actual location is confirmed later, the plugin retires its own fallback. **Nur Originalorte** disables fallback without changing the extra layers.
5. [Optional layers](../src/catalog.rs) use separate coordinate markers with their own handles. The plugin checks ownership before removal. Additional atlas entries come from the local `menyooStuff/names.json` if present.

The plugin calls internal game routines specific to this build. It does not write save files on disk or patch executable code. Unexpected interactions with other threads and automatic saves remain possible. Keep a backup for live testing.

## Manual checks in story mode

- Enable **Nur Originalorte** to isolate native cards. Compare a known store with an unvisited store of the same kind. Check the icon, color, localized name, description, features, security and value where available.
- Check the store and gas station separately. Compare the entries in `menyooStuff/plugins.log` with the map. A linked marker should respond to focus.
- Set a waypoint, change categories, visit one of the previewed locations, then switch the layers off and on. Your waypoint and naturally discovered locations should remain.
- Enable each additional layer on its own. Check dense areas and menu status. Before unloading, turn everything off and wait for zero pending updates, fallback markers and active hints.

## Sources and attribution

Map Blips began as a [standalone plugin crate](https://github.com/C1yHAX/menyoo-dx12/tree/4454e9e1b55a187208e8376864e35624ec444dbb/crates/menyoo-map-blips). This repository has its own build and history. The [MIT license](../LICENSE) covers the project code. The SDK retains [joeplenty's MIT notice](SDK-LICENSE.txt). Third-party data is documented in [SOURCES.txt](../data/SOURCES.txt). No Menyoo core binary, game archives, textures or language packs are bundled.
