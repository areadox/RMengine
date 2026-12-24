# RMengine

[🇩🇪 Deutsch](README.md) · 🇬🇧 English

A data-driven MUD driver (engine) in Rust. Rooms, items, monsters,
skills and spells are managed centrally in simple TOML files,
and you draw the landscape as a text picture. No programming is needed.

**How to build a world is described in [ANLEITUNG.en.md](ANLEITUNG.en.md).**

> **German and English:** the world editor and messages follow the system language (adjustable in the editor under 🌍 Worlds). Each world decides which language is used in the game with `sprache = "de"` or `"en"` in `welt.toml`; with `"en"` there are English commands such as `look`, `take` and `cast`. See [the guide](ANLEITUNG.en.md#language-german-or-english). This page gives the German commands with their English meaning in brackets. The included sample world is in German.

## Installation

**Windows:** Download the installer from the [release page](https://github.com/areadox/RMengine/releases/latest) and run it.

**Linux:**

```bash
curl -fsSL https://github.com/areadox/RMengine/releases/latest/download/install.sh | bash
```

**Updating:**

```bash
rmengine --update
```

On Windows this is also possible via the start menu. The world data remains unchanged.

Then connect:

```bash
telnet localhost 4000
```

Mudlet or any other MUD client works just as well.

## From source

```bash
cargo run --release              # start the server (port 4000)
cargo run --release -- --check   # only check the world data
cargo run --release -p rmeditor  # graphical world editor (opens ./daten)
```

The world editor lives in `editor/` as a separate program in the same Cargo workspace.
A plain `cargo build` still builds only the server.
How to use the editor is described in [ANLEITUNG.en.md](ANLEITUNG.en.md#the-graphical-world-editor).

## Publishing a new version

1. Increase the `version` in `Cargo.toml` and `editor/Cargo.toml` (we count up at the end: 0.2.1, 0.2.2, …) and commit.
2. On GitHub, start **Actions → Release → Run workflow**. Write the new features into the field *"Was ist neu?"* (German) and optionally *"What's new?"* (English): they appear in the release and during the update.

   Alternatively, push a tag:

   ```bash
   git tag v0.2.0
   ```

   ```bash
   git push origin v0.2.0
   ```

GitHub Actions then builds the Windows installer, the Linux package and the program files for
the update and publishes everything as a release.

## Features

- Telnet server for several players at once, with colours and hidden password input
- **MUD protocols** for programs such as Mudlet, TinTin++ or MUSHclient: GMCP (health bars, automapper, chat), MSDP, MCCP2 compression, NAWS (line width adapts to the window), TTYPE/MTTS, EOR/GA, CHARSET (UTF-8 or ISO-8859-1) and MSSP for MUD directories
- **Overworld:** a landscape that you draw as a text picture, with terrain-dependent visibility (forest reduces it, mountains block it, peaks give a wide view), towns and dungeons as entrances, special places, automatic descriptions and `weltkarte` (world map)
- ASCII town map generated automatically from the room coordinates, with floors, terrain types, legend and diagonals
- central management of items, monsters, skills and spells, all in TOML
- thorough checking of the data with German or English error messages and suggestions for typos
- `neuladen` (reload) while the game is running, and a **server console** in the engine's window (neuladen, wer, verkuende, rolle, fernwartung, ende … – reload, who, announce, role, remote maintenance, quit)
- Players are saved: inventory, equipment, skills, spells, visited rooms, playing time
- **Character sheet** (`sp`) with bars, equipment bonuses and progress; **player book** (Spielerbuch) for personal settings (map, brief mode, line width, title, password …)
- Monsters wander around their area and speak
- Spells with healing, mana and teleport, cooldowns and skill improvement; **shields and buffs** that last for a while (shield, armour, attributes, strength, speed, healing over time, poison)
- **Combat techniques** (`spezial`) with weapon strike, mana and stamina costs, stunning – for guilds only
- **Readiness** (`bereite`, prepare): the auto-attack uses a spell (with a wand) or a technique by itself
- **Money** with your own coin tiers (e.g. gold/silver/copper), **traders** (`waren`, `kaufe`, `verkaufe` – goods, buy, sell) and **teachers** (`lerne` – learn)
- **Selectable display styles** for trader lists, character sheet, player book and inventory (also as a figure), with preview in the editor
- **Scripts in Lua** – in separate files or directly on rooms, items and NPCs: your own commands (e.g. "kriech unter den tisch", crawl under the table) and events (enter, take, use, conversation, gift, attack …), which can also prevent normal actions; sandboxed, with a code editor in the world editor
- **Doors** with keys and secret doors, command **gib** (give) for players and NPCs
- **Day and night, seasons and weather** (night descriptions, indoors/outdoors)
- **Hunger and thirst**, **corpses** of defeated opponents (can be described, contain loot) and **anatomy** (hands for holding, mouth and paws for attacking – all with details)
- **Custom commands** with conditions (place, items, guild, costs, cooldown, chance) and effects (healing, money, items, teleport, spells, further commands) – editable in the editor
- **Races** (chosen at character creation), **guilds** and **professions** as a basis to build on
- **Tasks and quests** with steps (kill, bring, visit, talk) and rewards
- A map that grows with a **skill**
- Equipment slots, usable potions and food; **containers** (bags, backpacks, potion belts) with weight reduction and **carrying capacity**
- **Detailed descriptions:** details with any depth of sub-details, smells, sounds and touch (`riech`, `hoer`, `taste` – smell, listen, feel)
- **Library of general descriptions** (trees, sky, water, furniture …) that rooms, terrain types and overworld fields use via `nutzt = [...]`
- **NPCs in separate files** with conversations: standard questions (greeting, profession, task, news …) and topics of their own
- **Roles:** player, builder and admin, with their own commands
- **Real-time combat without rounds:** recovery time depending on the weapon, stamina, dodging, stances, fleeing, combat spells, aggressive and spell-casting monsters, loot
- **Levels and experience**, points to distribute, plus improving skills
- **Death and resurrection:** other players can help for 5 minutes, otherwise (or with `aufgeben`, give up) you wake up in the temple
- **Customising commands:** words, roles, help texts and switching off via `daten/befehle/`, plus your own **gestures** (`winke`, `verbeuge` … – wave, bow)
- **Templates and inheritance** (`erbt = "..."`, `vorlage = true`) for items, monsters, NPCs, spells, skills and descriptions
- **Remote maintenance:** server on Linux, world editor on the PC – fetch, edit and upload the world, encrypted and checked before it is applied
- **Graphical world editor** (`rmeditor`): create, move, connect and describe rooms on a map; edit all content (items, monsters, NPCs with trader/teacher, spells, quests, races, guilds, professions, world settings) and commands/gestures. Comments in the TOML files are kept when saving.

## Code overview (`src/`)

| File         | Content                                                      |
|--------------|--------------------------------------------------------------|
| `daten.rs`   | Data formats, loading and checking the world data            |
| `welt.rs`    | running state: players, monsters, tick, resets               |
| `befehle.rs` | all player commands                                          |
| `karte.rs`   | Map display for towns and dungeons                           |
| `oberwelt.rs`| Overworld: loading the map picture, visibility, fields as rooms, maps |
| `netz.rs`    | Telnet server and login                                      |
| `konsole.rs` | Commands in the server's console window                      |
| `telnet.rs`  | Telnet negotiation and MUD protocols (GMCP, MSDP, MCCP2 …)   |
| `clientdaten.rs` | Game data for clients: values, room, conversations, MSSP |
| `spieler.rs` | Saving, loading, passwords                                   |
| `text.rs`    | Colours, line wrapping, typo suggestions                     |
| `sprache.rs` | German/English; the English texts are in `en.txt` (macros: `sprache-makro/`) |
| `update.rs`  | Update function via GitHub releases                          |
| `beschreibung.rs` | Details, senses and library                             |
| `gespraech.rs` | NPC conversations                                          |
| `kampf.rs`   | Combat, levels, death and resurrection                       |
| `wirkung.rs` | Timed effects: shields, buffs, poison                        |
| `handel.rs`  | Money, traders and teachers                                  |
| `eigene.rs`  | Custom commands from `daten/eigene_befehle/`                 |
| `ernaehrung.rs` | Hunger and thirst                                         |
| `leichen.rs` | Corpses of defeated opponents                                |
| `koerper.rs` | Anatomy: hands, attacks with body parts                      |
| `zeit.rs`    | Day and night, seasons, weather                              |
| `tueren.rs`  | Doors: opening, closing, locking and unlocking               |
| `spieltest.rs` | Play tests: real world, a player types commands            |
| `skripte.rs` | Lua scripts (with `skripte_vorspann.lua`)                    |
| `neue_welt.rs` | Create an empty world (`--neue-welt`, also in the editor)  |
| `darstellung.rs` | Styles for trader lists, character sheet, player book; amounts of money (also in the editor) |
| `gemeinschaft.rs` | Races, guilds and professions                           |
| `quests.rs`  | Tasks and quests                                             |
| `behaelter.rs` | Bags and backpacks, carrying capacity                      |
| `bereitschaft.rs` | Spell/technique for the auto-attack (bereite)           |
| `fernwartung.rs` | Remote maintenance: encrypted access for the world editor |
| `fernwartung_protokoll.rs` | Remote maintenance messages (also used by the editor) |
| `befehlsliste.rs` | all built-in commands (also used by the editor)         |
| `befehlskonfig.rs` | befehle.toml: adjustments and gestures                 |

The world editor (`editor/src/`):

| File      | Content                                                               |
|-----------|-----------------------------------------------------------------------|
| `main.rs` | Program start, search for the data folder                             |
| `welt.rs` | Load and check rooms and save them preserving comments (`toml_edit`)  |
| `app.rs`  | Interface: map, room list, properties, undo (`egui`)                  |
| `inhalte.rs` | Content section: forms for all types, directly on the TOML files   |
| `schema.rs` | Which fields each type has (the forms are generated from this)      |
| `befehle.rs` | Load, check and save commands and gestures                         |
| `bereiche.rs` | Interface of the commands section                                 |
| `fernwartung.rs` | Connection to the server, fetching and uploading the working copy |
| `fenster.rs` | Windows "Server" and "Updates"                                     |

## Support

If the program helps you, I'd appreciate a coffee: [ko-fi.com/areadox](https://ko-fi.com/areadox) – voluntary, no strings attached.

## Licence

Copyright (C) 2026 areadox

RMengine is free software: you may redistribute and modify it under the terms of the **GNU General Public License, version 3** or (at your option) any later version – also commercially. Anyone who distributes a modified version must also publish its source code under the GPL. RMengine is provided without any warranty. You can find the full text in [LICENSE](LICENSE).
