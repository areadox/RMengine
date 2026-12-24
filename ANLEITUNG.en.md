# Guide for world builders

[🇩🇪 Deutsch](ANLEITUNG.md) · 🇬🇧 English

With RMengine you build a world **without programming**. The whole
world is in text files in the folder `daten/`. You change a file, type
`neuladen` (reload) in the game, and the change is there. No restart is needed for this.

> The game and the world editor are available in German and English, see
> [Language](#language-german-or-english). This guide shows the German commands with their
> meaning; in an English world you can type the English words instead. The names in the data
> files (`beschreibung`, `gegner` ...) are always German and must be written exactly as shown.
> Example texts from the sample world are left in German.

---

## 1. Installing and starting

### Windows

1. Download the file `RMengine-Setup-….exe` from the
   [release page](https://github.com/areadox/RMengine/releases/latest)
   and run it. Administrator rights are not needed. It is installed to
   **Documents\RMengine** (`Dokumente\RMengine`).
   During the first installation you choose the world:
   - **Beispielwelt "Eichenhain"** (sample world): village, forest, merchants, guilds and quests –
     good for trying things out and learning from
   - **Leere Welt** (empty world): just one starting room, for building your own

   During an update you are not asked; your world stays as it is.
2. In the Start menu, under **RMengine**, you will find:
   - *RMengine starten* (Start RMengine): starts the server in a console window (see
     "The server console")
   - *Weltdaten bearbeiten* (Edit world data): opens the folder with your world
   - *Weltdaten prüfen* (Check world data): looks for errors in the files
   - *Nach Updates suchen* (Check for updates): installs a new version
   - *Anleitung* (Guide): this guide in German, and *Guide (English)*: this file

At the first start, the Windows firewall asks for permission. Allow access so
that players can connect.

It also works without installation: unpack `RMengine-windows-x86_64-portable.zip`
and start `rmengine.exe`.

### Linux

```bash
curl -fsSL https://github.com/areadox/RMengine/releases/latest/download/install.sh | bash
```

During the first installation, the script asks whether the sample world or an
empty world should be created. Without being asked, it works like this:

```bash
curl -fsSL https://github.com/areadox/RMengine/releases/latest/download/install.sh | bash -s -- --leere-welt
```

(or `--beispielwelt` for the sample world). The program ends up in `~/.local/share/rmengine`, the
world in `~/.local/share/rmengine/daten`. After that:

```bash
rmengine            # start the server
rmengine --pruefen  # check the world data
```

### Creating an empty world

You can also create an empty world at any time later, e.g. to build your own
next to the sample world:

```bash
rmengine meinewelt --neue-welt     # creates the folder "meinewelt"
rmengine meinewelt                 # and starts it
```

The empty world has a complete `welt.toml` (with explanations,
terrain types, money and display), a starting room and the usual folders.
An existing world is never overwritten. Open the folder in the
world editor and start building.

### Language: German or English

Every world has a language. It is set in `welt.toml`:

```toml
[welt]
sprache = "en"     # or "de"
```

- It applies to everything the engine itself says: help, messages, score,
  player's book, checks and server console. **Your own texts** (rooms, items,
  conversations ...) are not translated.
- With `"en"` there are English commands (table below). The German words keep working.
- The names of fields and values in the TOML files (`beschreibung`, `gegner` ...) and the
  Lua functions stay German in both languages. The editor shows the English meaning.
- `rmengine myworld --new-world --language en` creates an empty English world.
  Without `--language` the system language is used.
- The **world editor** has its own setting: 🌍 Worlds → *Sprache / Language*.
- The command line options also exist in English: `--check`, `--new-world`, `--remote`,
  `--remote-off`, `--no-update-check`.

| English | German |
|---|---|
| `look`, `examine`, `l`, `x` | `schau` |
| `smell` | `riech` |
| `listen` | `hoer` |
| `touch`, `feel` | `taste` |
| `go`, `walk` | `gehe` |
| `map` | `karte` |
| `worldmap` | `weltkarte` |
| `time`, `weather` | `zeit` |
| `open` | `oeffnen` |
| `close` | `schliessen` |
| `unlock` | `aufschliessen` |
| `lock` | `abschliessen` |
| `take`, `get` | `nimm` |
| `drop` | `lege` |
| `inventory`, `i`, `inv` | `inventar` |
| `put` | `stecke` |
| `wear`, `wield`, `equip` | `anlegen` |
| `remove` | `ausziehen` |
| `use`, `drink`, `eat` | `benutze` |
| `give` | `gib` |
| `say` | `sage` |
| `ask` | `frage` |
| `talk` | `rede` |
| `emote`, `me` | `emote` |
| `shout`, `yell` | `rufe` |
| `who` | `wer` |
| `kill`, `attack` | `toete` |
| `consider`, `con` | `schaetze` |
| `dodge`, `duck` | `ausweichen` |
| `stance` | `haltung` |
| `flee` | `flieh` |
| `stop` | `stopp` |
| `revive` | `wiederbeleben` |
| `release` | `aufgeben` |
| `spells` | `zauber` |
| `cast` | `zaubere` |
| `special`, `technique` | `spezial` |
| `ready` | `bereite` |
| `effects`, `affects`, `buffs` | `wirkungen` |
| `shop`, `goods` | `waren` |
| `buy` | `kaufe` |
| `sell` | `verkaufe` |
| `learn` | `lerne` |
| `money` | `geld` |
| `quests`, `quest`, `journal` | `aufgaben` |
| `accept` | `annehmen` |
| `turnin`, `handin` | `abgeben` |
| `abandon` | `abbrechen` |
| `race` | `rasse` |
| `guild` | `gilde` |
| `professions`, `profession` | `beruf` |
| `join` | `beitreten` |
| `resign` | `austreten` |
| `score`, `sc`, `status`, `stats` | `spielstand` |
| `raise`, `train` | `steigere` |
| `skills` | `fertigkeiten` |
| `settings`, `options` | `spielerbuch` |
| `read` | `lies` |
| `colour`, `color` | `farbe` |
| `save` | `speichern` |
| `help` | `hilfe` |
| `quit`, `exit` | `ende` |
| `reload` | `neuladen` |
| `check` | `pruefen` |
| `where` | `wo` |
| `goto` | `springe` |
| `create` | `erschaffe` |
| `summon` | `beschwoere` |
| `list` | `liste` |
| `reset` | `zuruecksetzen` |
| `role` | `rolle` |
| `kick` | `rauswerfen` |
| `announce` | `verkuende` |
| `teach` | `lehre` |
| `giveexp` | `erfahrung` |
| `givemoney` | `gebegeld` |
| `saveall` | `speichernalle` |

Directions: `north`/`n`, `east`/`e`, `south`/`s`, `west`/`w`, `northeast`/`ne` ..., `up`/`u`,
`down`/`d`, `enter`, `leave`.

### Connecting

Connect with a MUD client, for example
[Mudlet](https://www.mudlet.org) (server `localhost`, port `4000`), or in the
terminal with:

```bash
telnet localhost 4000
```

**Important:** Enter your own character name in `welt.toml` under `admins`
and create this character straight away. It is then an admin and can assign further
roles in the game (see "Roles: player, builder, admin").

### The server console

The server runs in a console window (on Windows the black window
opened by "RMengine starten", on Linux the terminal). There you see who
signs in and out, and you can type commands:

| Command                | Effect                                               |
|------------------------|------------------------------------------------------|
| `hilfe`                | all console commands                                 |
| `neuladen`             | read in the world data again; the players stay in the game |
| `pruefen`              | check the world data without adopting it             |
| `wer`                  | who is playing right now, where and with which client |
| `verkuende <text>`     | message to all players                               |
| `rolle <name> <role>`  | assign a role (spieler (player), baumeister (builder), admin), also for characters who are not currently in the game |
| `speichern`            | save all players immediately                         |
| `fernwartung`          | remote maintenance for the world editor: `fernwartung ein` switches it on immediately (the first time with a new access key), `fernwartung neu` generates a new key, `fernwartung aus` switches it off, without an addition it shows the state |
| `ende`                 | save everyone and stop the server                    |

If you have changed something in the world editor, simply type `neuladen` here.
Ctrl+C or closing the window also saves all players first.
If the server runs as a service without a window (Linux, systemd), there is no
console. Then use `neuladen` in the game or remote maintenance.

### Updating

At start-up, RMengine reports if there is a new version. Engine and
world editor always have the same version number and are updated
**together**:

- **In the world editor:** **⟳ Updates** at the top right. There you select what
  is updated:
  - the world editor itself,
  - the engine on this PC (if it is next to the editor),
  - the engine on the server (if you work via remote maintenance). The
    server saves all players and restarts with the new version.

  After that, the editor restarts at the press of a button.
- **Windows:** Start menu → *RMengine* → *Nach Updates suchen*, or simply install the new
  installer over the old version.
- **Linux:**

  ```bash
  rmengine --update
  ```

  This updates engine and editor together.

Only the program is replaced. **Your world in the folder `daten` and the
saved games in the folder `spieler` remain unchanged.**

### For developers

With Rust installed (<https://rustup.rs>), you start the server from
source with `cargo run --release` and check the data with
`cargo run --release -- --pruefen`.

---

## 2. Server on Linux, editor on the PC (remote maintenance)

A common setup: the engine runs permanently on a Linux server, and you
build the world conveniently on the Windows PC. The world editor fetches the world from
the server, you edit it and upload the changes again.

### 1. Setting it up on the server

```bash
curl -fsSL https://github.com/areadox/RMengine/releases/latest/download/install.sh | bash
```

```bash
rmengine --fernwartung
```

If the server is already running in a window (for example on Windows), type
`fernwartung ein` in the server console instead. This takes effect immediately, without a
restart.

This shows three things. Write them down:

- the **port** (4001) that you have to open in the firewall, together with the
  game port 4000,
- the **access key** (e.g. `WFRTF-GGZTZ-RK82T-UL2SY-UZD4W`). It is only
  shown this one time,
- the server's **fingerprint**.

Open the firewall, for example with `ufw`:

```bash
sudo ufw allow 4000/tcp
```

```bash
sudo ufw allow 4001/tcp
```

Then start (or restart) the server. The log then says
"Fernwartung aktiv auf Port 4001" (remote maintenance active on port 4001).

### 2. Connecting on the PC

1. Open the world editor. Click **🌐 Server** on the start page or at the
   top right.
2. Enter the server's address (e.g. `meinserver.de` or `203.0.113.5`) and the
   access key. By default, the working copy ends up under
   *Dokumente\RMengine-Server\<servername>*.
3. **Verbinden und Welt holen** (Connect and fetch world). The first time, the editor shows the
   server's fingerprint. Compare it with the one from step 1, and only
   if they match, click *Stimmt überein – verbinden* (Matches – connect).

After that, the working copy is in the editor's world selection (🌐 with the
address). With *Schlüssel auf diesem PC merken* (Remember key on this PC), you never have to enter address and key
again: open the world in the selection, done.

### 3. Working

- Edit the world as usual: rooms, spells, commands.
- **⬆ Hochladen** (Upload) transfers all changed files. The editor saves unsaved changes
  itself first. The server **first checks the world in
  a copy**. Only if it is free of errors does it adopt it and reload it immediately in the running game
  (if ticked). In case of errors, everything on the server stays
  as it was, and you see the list of errors.
- If someone has changed the same files on the server in the meantime, the
  editor warns before it overwrites anything.
- **⬇ Neu vom Server holen** (Fetch again from server) fetches the current state. The editor warns if
  local changes would be lost.
- **Auf dem Server prüfen** (Check on the server) and **Im Spiel neu laden** (Reload in the game) act directly on the
  server.

### Security

- The connection is **encrypted** (TLS). The editor checks the
  fingerprint at every connection. If it reports a *different* fingerprint than
  the first time, do not connect. Exception: you deliberately generated the
  certificate anew on the server.
- Nothing works without the access key, and wrong attempts are slowed down.
  Only a hash of the key is on the server.
- Via remote maintenance, **only the world files** can be reached. Saved games
  and programs are excluded.
- **New key:** run `fernwartung neu` in the server console or
  `rmengine --fernwartung` once more. The old one is then no longer valid.
- **Switching off:** `fernwartung aus` in the server console (immediately) or
  `rmengine --fernwartung-aus` (from the next start).
- **Viewing the state:** `fernwartung` in the server console.
- The files `fernwartung.toml`, `fernwartung.crt` and `fernwartung.key`
  are next to the data folder. Nobody else may get `fernwartung.key`.

### Keeping the server running permanently (systemd)

So that the engine starts by itself after a server restart, you create
a service. The file `/etc/systemd/system/rmengine.service` (as root;
replace `BENUTZER` with your user name):

```ini
[Unit]
Description=RMengine MUD-Server
After=network-online.target

[Service]
User=BENUTZER
WorkingDirectory=/home/BENUTZER/.local/share/rmengine
ExecStart=/home/BENUTZER/.local/share/rmengine/rmengine --keine-updatepruefung
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl enable --now rmengine
```

You see the log with `journalctl -u rmengine -f`. Updates via the editor
work here too: the engine replaces itself and restarts by itself.

---

## 3. Commands for players

`hilfe` (help) shows the most important commands.

**Selections also work with numbers:** lists in the game are numbered, and instead of
the name you can type the number: when choosing a race (`3` or `info 2`),
for `waren` (goods: `kaufe 2`, `kaufe 3 5` = number 5 three times, `lerne 1`), for
`zauber` (spells: `zaubere 4`, `spezial 6 ratte`), for quests (`annehmen 1` (accept),
`abbrechen 1` (cancel)) and for `beitreten` (join) and `austreten` (leave).

**Giving:** `gib brot an bert`, `gib 50 bert` (money in the smallest coin) –
to players and to NPCs (whether an NPC accepts something is decided by its script).
**Doors:** `oeffne tuer` (open), `schliesse tuer` (close), `aufschliessen tuer` (unlock),
`abschliessen tuer` (lock) (chapter 25).

Two commands belong to every character:

### Score (`spielstand` or `sp` for short)

```
Spielstand von Bert der Wanderer

  Lebenspunkte [####################]  100/100
  Mana         [##########----------]   25/50

Werte
  Stärke          11 (+1)
  ...
Ausrüstung
  Waffe         ein Kurzschwert
Können
  Fertigkeiten  3  (beste: Magie 4, Heilkunde 2, Schwertkampf 1)
  Zauber        3  (Kleine Heilung, Heimkehr, Feuerpfeil)
Unterwegs
  Aufenthalt    Der Dorfplatz
  Erkundet      12 von 25 Räumen (48%)
  Spielzeit     1 Std 23 Min, dabei seit 23.11.2026
```

It shows hit points and mana, attributes, equipment, skills and spells, whereabouts, explored rooms and playing time.
Bonuses from worn equipment appear in brackets after the value.

What the score looks like is defined by the world in `[darstellung]` (chapter 18):
as a "bogen" (sheet) with frame and bars, "kompakt" (compact) in a few lines or "beides" (both) –
then `sp` shows the compact form and `sp voll` the whole sheet.

### Player's book (`spielerbuch`, `buch` or `lies spielerbuch`)

Here every player sets what the game looks like for them. Changes are made
with `spielerbuch <setting> <value>`, for example
`spielerbuch karte aus`. The settings are numbered: `spielerbuch 2`
switches the second one over (on/off) or moves on to the next value
(e.g. klein → normal → gross).

| Setting          | Values                | Effect                                       |
|------------------|-----------------------|----------------------------------------------|
| `farben`         | an / aus (on / off)   | coloured texts                               |
| `karte`          | an / aus              | map when looking around                      |
| `kartengroesse`  | klein / normal / gross (small / normal / large) | size of the map    |
| `kartenlage`     | daneben / oben (beside / above) | room text next to the map or below it |
| `kurz`           | an / aus              | no room description when walking             |
| `breite`         | auto or 40 to 200     | line width; auto = as wide as the window     |
| `prompt`         | an / aus              | input line with hit points and mana          |
| `ankuendigungen` | an / aus              | messages when players come and go            |
| `npc`            | an / aus              | sayings of inhabitants and animals           |
| `titel`          | text or `loeschen` (delete) | e.g. "der Wanderer", appears after the name |
| `beschreibung`   | text or `loeschen`    | what others see when they look at you        |
| `passwort`       | `<old> <new>`         | change password                              |

All settings are saved immediately.

### Display names

IDs may not contain umlauts. You define what attributes and equipment slots are called in the game
in `welt.toml`:

```toml
[namen]
staerke = "Stärke"
koerper = "Körper"
```

---

## 4. The structure of the data folder

```
daten/
  welt.toml            basic settings, starting values, terrain types
  raeume/*.toml        rooms
  gegenstaende/*.toml  items
  monster/*.toml       monsters and animals
  npcs/*.toml          NPCs with conversations, one NPC per file
  beschreibungen/      general descriptions (trees, sky, furniture ...)
  befehle/             adapting commands and your own gestures
  eigene_befehle/      your own commands with conditions and effects (chapter 12)
  quests/, rassen/, gilden/, berufe/   quests, races, guilds, professions
  koerper/             body types: hands, mouth, paws ... (chapter 22)
  wetter/              weather types (chapter 23)
  skripte/             Lua scripts: your own commands and events (chapter 24)
                       (scripts can also be directly in rooms, items and NPCs)
  vorlagen/            templates from which other entries inherit
  fertigkeiten/*.toml  skills
  zauber/*.toml        spells
  oberwelt/            the landscape (see section 7)
```

The folders are only there to help keep things tidy. The driver reads **all** `.toml` files
in the data folder and in all subfolders, and every file may contain any kind of
entry. So you can also write a whole area with rooms, monsters and
items into one file `gebiete/sumpf.toml`.

### Basic rules for TOML files

```toml
# A comment (is ignored)
text     = "In quotation marks"
zahl     = 42
schalter = true                       # or false
liste    = ["eins", "zwei"]
tabelle  = { nord = "raum_a", ost = "raum_b" }
langtext = """
A text across
several lines."""
```

`[[raum]]` starts a **new** room, `[[gegenstand]]` a new item
and so on.

### IDs

Every entry has an `id`. Entries refer to each other via the ID. IDs
consist only of lower-case letters without umlauts, digits and `_`, for example
`alte_eiche` or `heiltrank2`.

### Colours

You can set colours in all texts: `"Ein {rot}gefährlicher{/} Ort"`.
`{/}` switches the colour off again.
Available are: `rot gruen gelb blau magenta cyan weiss grau schwarz hellrot
hellgruen hellgelb hellblau hellmagenta hellcyan hellweiss fett`
(red, green, yellow, blue, magenta, cyan, white, grey, black, the light variants with `hell…`, bold).

---

### Templates and inheritance

Many entries are similar: all weapons go in the slot `waffe`, all
potions are of type `trank`, all villagers are peaceful. Instead of repeating this
everywhere, you create a **template** and let other entries **inherit**
from it:

```toml
# daten/vorlagen/gegenstaende.toml
[[gegenstand]]
id         = "vorlage_waffe"
vorlage    = true            # only there to inherit from, does not appear in the world
name       = "eine Waffe"
typ        = "waffe"
platz      = "waffe"
fertigkeit = "schwertkampf"
erholung   = 2.0

# daten/gegenstaende/ausruestung.toml
[[gegenstand]]
id       = "dolch"
erbt     = "vorlage_waffe"   # takes over typ, platz, fertigkeit, erholung ...
name     = "ein Dolch"
erholung = 1.3               # ... and only overrides what is different
eigenschaften = { schaden = 3 }
```

- **Items, monsters, NPCs, spells, skills and
  descriptions** can inherit. NPCs may also inherit from monster templates.
- **Tables** such as `eigenschaften` or `[npc.gespraech]` are merged:
  for example, the innkeeper inherits the common answers of all villagers and
  adds their own. **Lists** such as `schluesselwoerter` are replaced.
- A template can itself inherit, and it can be in a different file
  from the entries that inherit from it.
- Rooms do not inherit. Every room is unique.
- The check reports unknown templates (with a suggestion) and circular inheritance.

In the sample world, the templates are in `daten/vorlagen/`: weapons,
armour, potions, food, predators, villagers, healing and combat spells.

---

## 5. Rooms and the map

```toml
[[raum]]
id       = "dorfplatz"        # mandatory
name     = "Der Dorfplatz"    # mandatory
x = 0                         # mandatory: position on the map
y = 0
z = 0                         # floor (optional, default 0)
gebiet   = "dorf"             # optional: monsters do not wander out of their area
gelaende = "platz"            # appearance on the map (from welt.toml)
symbol   = "Y"                # optional: own map character just for this room
farbe    = "hellgruen"        # optional: own colour
beschreibung = """
Text that the player reads when looking around. Line breaks are set
automatically. An empty line starts a new paragraph."""
ausgaenge    = { nord = "hauptstrasse", ost = "taverne" }
gegenstaende = ["apfel", "apfel"]   # lie on the ground here
monster      = ["wirt"]             # live here

[raum.details]                # things that can be looked at with "schau brunnen"
brunnen = "Ein alter Brunnen aus Stein."
```

**Coordinates:** `x` increases to the **east**, `y` to the **north**, `z`
**upwards**. So a room north of (0,0) is at (0,1). The map results
automatically from the coordinates.

**Directions:** `nord nordost ost suedost sued suedwest west nordwest hoch runter rein raus`
(north, north-east, east, south-east, south, south-west, west, north-west, up, down, in, out)

An exit may also point directly to a field of the overworld, for example
`raus = "ow:36:11"`.

**Ways back:** If A leads north to B, B automatically gets an exit
south to A (can be switched off with `ausgaenge_beidseitig = false` in `welt.toml`).

If an exit does not match the coordinates (exit `ost`, but the target room is
not exactly to the east), you get a warning. The exit still works,
only the line on the map is missing.

### The town map

Every room is a box. In the middle is the room's `symbol`, `X` is
you, `@` are other players:

```
+-------------+
|******|******|
|*****( )*(M)-|
|******|*/****|
|*[S]-(X)-[K]*|
|******|******|
|*****[T]*****|
|*************|
+-------------+
```

In `welt.toml` you set:

```toml
karten_radius      = 1          # 1 = 3x3 rooms; the command "karte" shows more
karte_daneben      = true       # room description to the right of the map (false = below)
stadtkarte_stil    = "kasten"   # or "linien": one character per room, without frame
karten_hintergrund = "*"        # fill character, e.g. "*" or " "
```

**Larger map through a skill:** With `karten_fertigkeit`, the map becomes
larger the better you master a skill:

```toml
karten_fertigkeit        = "orientierung"  # "" = off
karten_fertigkeit_stufen = 10              # one field more every 10 levels
karten_fertigkeit_max    = 3               # at most 3 fields more
```

This applies to the town map and the overworld (where you also see further).
You learn the skill from a teacher, for example.

With `karte_daneben = true`, the room description is to the right of the map
and continues below it in full width:

```
[Dorf]            Der Dorfplatz
+-------------+   Du stehst auf dem kopfsteingepflasterten Dorfplatz von
|******|******|   Eichenhain. In der Mitte plätschert ein alter Brunnen. Im
|*[L]-( )*(M)-|   Osten hängt das Schild einer Taverne, im Westen hörst du
|******|*/****|   Hammerschläge. Eine Straße führt nach Norden, im Süden
|*[S]-(X)-[K]*|   erhebt sich ein kleiner Tempel.
|*o**/*|******|   Ausgänge: Norden, Nordosten, Osten, Süden, Südwesten und
|o(G)&[T]*****|   Westen
|~~~~~~~~~****|
+-------------+
```

If the player's window is too narrow (fewer than 25 characters next to the
map), the map is automatically placed above. Every player can choose this themselves in the
player's book with `spielerbuch kartenlage oben` or `daneben`.

### Terrain types (in welt.toml)

```toml
[gelaende.haus]
name     = "Gebäude"   # appears in the legend
klammern = "[]"        # box on the map: "()" outside, "[]" building, "{}" forest ...
symbol   = "#"         # only for the style "linien"
farbe    = "hellweiss"
```

The letter in the box is determined by the room itself, for example
`symbol = "K"` for the pub (Kneipe). With `klammern = "<>"`, a single room can also
get its own brackets.

### Special places, houses and enterable areas

A **letter** in the box marks a special place, such as a shop,
a spot with an NPC or a building that can be entered:

```toml
[[raum]]
id     = "gartentor"
name   = "Vor dem Kräutergarten"
symbol = "G"
x = -1
y = -1
ausgaenge = { nordost = "dorfplatz", rein = "kraeutergarten" }
```

With `rein` you go inside. The way back `raus` is created automatically in the target room.
The inside gets **its own map** so that it does not overlap with the
town plan:

```toml
[[raum]]
id    = "kraeutergarten"
name  = "Im Kräutergarten"
karte = "kraeutergarten"    # all rooms with the same karte form one plan
x = 0
y = 0
```

Rooms without `karte` are all together on the common plan.

### Trees, water and other decorations

You can place decorations around the boxes:

```
|*o**/*|******|
|o(G)&[T]*****|
|~~~~~~~~~****|
```

```toml
# for a terrain type (applies to all rooms of this type)
[gelaende.garten]
deko        = "o&"     # these characters are scattered
deko_dichte = 45       # percent of the free positions

# or for a single room
deko_richtung = { sued = "~", suedost = "~" }   # a whole side: a stream
```

You define the colours of the decorations in `welt.toml`:

```toml
[deko]
"o" = "gruen"
"&" = "hellgruen"
"~" = "hellblau"
```

Decorations only appear in places where no path runs, and they are
always in the same place. The map therefore looks the same every time you look around.

### The graphical world editor

Instead of writing rooms into the TOML files by hand, you can also build them on a map with the
**world editor** (`rmeditor`). It reads and writes exactly
the same files as the server.

- **Windows:** Start menu → *RMengine* → *Welteditor*
- **Linux:** *RMengine Welteditor* in the application menu or `rmeditor` in the terminal
- **From source:** `cargo run --release -p rmeditor` (opens `./daten`)

The editor needs a graphical desktop. It is automatically updated along with
`rmengine --update`.

**World selection:** At start-up, the editor shows the worlds you have already
edited: local folders (💻) and working copies from the server (🌐, with
remembered key). From there you can also open another folder, create a
new empty world or connect to a server. While you are working,
the button **🌍 Welten** (Worlds) at the top right changes the world. If the editor should open the
last used world straight away, remove the tick at *Beim Start diese Auswahl
zeigen* (Show this selection at start-up). The list is in `%APPDATA%\RMengine\editor.json` (Windows) or
`~/.config/rmengine/editor.json` (Linux).

- **Left:** choose map and level (`z`), search for rooms and jump to them.
- **Centre:** the map. A click selects a room. Dragging moves it.
  A double-click on an empty field creates a new room. If the field is
  next to the selected room, both are connected straight away.
- **Connecting:** Choose the tool *Verbinden* (Connect) on the left or hold Shift. Then drag
  from one room to another. If you let go on an empty field, a new, connected room
  is created there.
- **Right:** all properties of the room: name, description, terrain, exits,
  senses, items, monsters, NPCs and `nutzt`. Exits shown in grey are the
  ways back that the server creates automatically.
- **Right-click:** define the starting room (★) or place of revival (✚),
  cut a connection, delete a room.
- **Check:** At the top you see how many errors and notes there are. A click on it
  shows the list, and a click on an entry jumps to the room. *Mit Engine
  prüfen* (Check with engine) starts `rmengine --pruefen` for the saved state.
- **Overworld:** Under *Karte* (Map) there is the entry *🌍 Oberwelt*. It shows
  `karte.txt` with all fields, entrances and places. The coordinate under the mouse
  is in the ruler and in the status bar, counted exactly as in `oberwelt.toml`
  (`x` = column, `y` = line, from 1). A click on a field shows the details on the right.
  There you can copy `ow:x:y` or `x = … / y = …` or enter the field directly as
  the exit `raus` of the last selected room.
- **Ctrl+S** saves, **Ctrl+Z** undoes, **Ctrl+Y** redoes.
- **Right-click** in a text field: cut, copy, paste, select all,
  copy all, undo. Right-click on a room in the
  list or on the map and on entries under 📚 Inhalte: copy ID,
  copy name, create a copy, delete and more.

At the top you switch between three areas:

- **🗺 Räume** (Rooms): the map, as described above.
- **📚 Inhalte** (Contents): everything except rooms and commands. At the top left you choose the kind:
  items, monsters, NPCs (with conversation, merchant, teacher, guild and
  profession), skills, spells and techniques, tasks and quests, races,
  guilds, professions, general descriptions, plus the world settings, the
  start of new characters and the combat rules.
  - Below are the entries, sorted by file. **+ Neu** (New), **Kopieren** (Copy)
    and **Löschen** (Delete) create or remove entries. A new NPC automatically
    gets its own file.
  - The form is in the centre. The engine absolutely needs fields marked with *.
  - You choose references from lists: items, monsters, rooms, skills
    and so on. A reference to nothing is shown in red.
  - If an entry inherits from a template, the inherited values are shown in grey in the field.
    Empty fields are not saved; the default value or the
    template then applies.
  - If you rename an ID, adjust the references to it yourself. The check
    at the top shows you where something is missing.
- **⌨ Befehle** (Commands): all built-in commands (yellow = adapted, struck through =
  switched off) and all gestures. For commands, you change words, role,
  help text and call; *Auf Standard zurücksetzen* (Reset to default) reverts everything. For
  gestures, you see a preview at the bottom of what the texts look like in the game.
  It is saved in `daten/befehle/`, and only what differs from the default.

The check at the top counts errors in all three areas, for example a word
that belongs to two commands, a spell with an unknown skill or a
quest without a giver.

When saving, the editor only changes what you have really changed. Comments,
empty lines, `details` and everything else the editor does not know are kept in the
files. If you rename a room, it adjusts all references: exits,
`startraum`, `wiederbelebung_raum`, overworld entrances and teleport spells.

---

## 6. Describing in detail

### Details with sub-details and all senses

A detail can be a simple text:

```toml
[raum.details]
schild = "Auf dem Schild steht: 'Zum Goldenen Eber'."
```

Or very detailed, with search words, senses and sub-details at any
depth:

```toml
[raum.details.brunnen]
text      = """
Der Brunnen von Eichenhain ist älter als jedes Haus im Dorf. In den
Rand hat jemand etwas eingeritzt."""
woerter   = ["dorfbrunnen", "schacht"]     # further search words
geruch    = "..."                          # smell: riech brunnen
geraeusch = "Tief unten plätschert Wasser." # sound: hoer brunnen
gefuehl   = "Die Steine sind kühl."         # touch: taste brunnen

[raum.details.brunnen.details.rand]
text    = "In den Stein ist geritzt: 'Erbaut im Jahre 312'."
woerter = ["inschrift"]
gefuehl = "Mit dem Finger kannst du die Buchstaben nachfahren."
```

Players can then enter `schau brunnen`, `schau inschrift`, `taste rand` or
`schau rand des brunnens`.

**Rooms, terrain types, items, monsters and NPCs** all have
`geruch` (smell), `geraeusch` (sound) and `gefuehl` (touch). Without a target (`riech`, `hoer`, `taste`),
they describe the whole room. If a room has no text of its own, that of
its terrain type applies. Items and monsters can also have `details`, for
example the hilt of a sword or the teeth of a wolf.

### The library: general descriptions

`daten/beschreibungen/allgemein.toml` contains things that look the same
everywhere: sky, clouds, wind, earth, stones, grass, flowers, moss, trees (oak,
beech, birch, fir, willow, lime …) including bark, branches, leaves and roots,
water, stream, lake, sea, birds, insects, paths, paving, walls, doors,
windows, fire, candles, furniture and much more.

To use them, just write `nutzt` (uses):

```toml
[[raum]]
id    = "lichtung"
nutzt = ["gras", "blumen", "eiche", "himmel"]

[gelaende.wald]                       # applies to ALL forest rooms
nutzt = ["baum", "eiche", "moos", "farn", "laub"]

[feld."*"]                            # applies to all forest fields of the overworld
nutzt = ["baum", "eiche", "moos"]
```

A library entry can itself use others (the oak uses "baum" (tree), which
in turn uses bark, branches, leaves and roots). So a player at the clearing can
also enter `taste rinde` or `schau wurzeln`. In the overworld you
additionally see what is on the neighbouring fields.

You create your own entries in the same way, preferably in further files in
`daten/beschreibungen/`:

```toml
[[beschreibung]]
id      = "eiche"
woerter = ["eichen", "eichbaum"]
text    = "Eine mächtige Eiche ..."
geraeusch = "Die Eiche knarrt leise im Wind."
nutzt   = ["baum"]

[beschreibung.details]
eicheln = "Glatte, braune Eicheln ..."
```

**Precedence:** A room's own details always take precedence. A room with its
own detail `brunnen` shows its text and not the library's general
well.

---

## 7. The overworld (landscape)

For towns, houses and caves you build individual rooms as above. For the **wide
land in between**, you draw a map instead. Every character in it is
a field that can be walked on:

```
daten/oberwelt/
  karte.txt        the drawn landscape
  oberwelt.toml    what the characters mean, entrances, special places
```

`karte.txt` is an ASCII picture of the landscape, and that is how it appears in the game too
(north is at the top):

```
~~~~AAAA/^\/^.....*******....~~~
~~~AAA/^\=\/......***=***.....~~
~~~~~/\..====.......=........~~
~~~~~...........=======...%%%.~~
```

A space means: there is nothing here. You can draw mountains as small pictures
(`/^\`, `/\`): you simply define `/`, `^` and `\` all as
"Gebirge" (mountains).

In the game you see a section in the frame. `X` is you, fields out of sight
remain empty:

```
+-----------------+
|        ~~~~~~~~~|
|    ^^^^/^\/^....|
|  ^/^\/+\/.....**|
|^\/^\/=\X.....** |
|/^\..=..........*|
+-----------------+
```

```toml
[oberwelt]
anzeige_breite = 8          # fields to the left and right (8 and 4 result in 17x9)
anzeige_hoehe  = 4          # fields above and below
stil           = "kompakt"  # or "weit": spaces between the fields, without frame
```

### Defining characters

```toml
[feld.W]
name   = "Dunkelwald"        # title of the field and name in the legend
fern   = "dichten Wald"      # "Im Norden siehst du dichten Wald."
symbol = "♣"                 # display in the game (if not given: the character itself)
farbe  = "gruen"
begehbar = true              # walkable; false: sea, rock face ...
sicht  = -1                  # whoever stands here sees 1 field less far
sichtbehinderung = 2         # every forest field in between costs 2 fields of sight
blockiert_sicht = false      # true: you see nothing behind it (mountains)
hoehe  = 0                   # height, see below
beschreibungen = ["Alte Eichen ...", "Farne wachsen ..."]  # variety
```

Characters such as `~`, `.` or `%` must be in quotation marks: `[feld."~"]`.
The backslash is written twice: `[feld."\\"]`.

### Sight

The map in the game only shows what the character can see:

- **Basic sight range:** `sicht` under `[oberwelt]`. The field you are standing on
  changes it: mountains and hills increase it, forest reduces it.
- **Forest and fog** (`sichtbehinderung`) shorten the view through them.
  On a road through the forest, you therefore see far along the road but hardly to
  the side.
- **Mountains** (`blockiert_sicht = true`) hide everything behind them. Anyone standing
  on a mountain themselves sees over mountains of the same or lower `hoehe`.
  Higher peaks still block the view.

### Entrances to towns and dungeons

```toml
[[eingang]]
x      = 36              # column in karte.txt (from 1)
y      = 11              # line in karte.txt (from 1)
name   = "Eichenhain"
raum   = "osttor"        # this room is entered with "rein"
symbol = "O"
farbe  = "hellgelb"
beschreibung = "Vor dir liegt das Osttor von Eichenhain."
```

The exit `raus` is created automatically in the room `osttor`. It leads back to
this field. Entrances can be seen on the map from afar, and the
description mentions them: "In der Ferne im Osten liegt Eichenhain." (Eichenhain lies in the distance to the east.)

### Special places

```toml
[[ort]]
x = 15
y = 4
name   = "Der Steinkreis"
symbol = "*"             # optional: visible on the map and recognisable from afar
beschreibung = "Zwölf uralte Steine ..."
gegenstaende = ["manatrank"]
monster      = ["wolf"]

[ort.details]
steine = "In jeden Stein ist ein Sternbild gemeißelt."
```

### Finding coordinates

- Text editors usually show line and column in the status bar at the bottom.
- In the game, the builder command `wo` (where) gives the field's coordinates.
- Every field has the room ID `ow:x:y`. With it you can jump
  (`springe ow:15:4`) or have a spell teleport there.

### World map

`weltkarte` shows the whole overworld. For this, players need an item with
the property `landkarte = 1`, builders do not.

---

## 8. Items

```toml
[[gegenstand]]
id        = "heiltrank"
name      = "ein roter Heiltrank"         # as it appears in a sentence
akkusativ = "einen roten Heiltrank"       # accusative for "Du nimmst ..." (optional)
schluesselwoerter = ["trank", "heiltrank"] # so that "nimm trank" finds it
typ       = "trank"
platz     = ""             # where it is worn (empty = cannot be worn)
gewicht   = 1              # weight
wert      = 25             # value
tragbar   = true           # false = cannot be picked up
bodentext = "Eine Flasche liegt im Staub."   # optional: text when on the ground
beschreibung = "Eine kleine Flasche mit roter Flüssigkeit."
eigenschaften = { heilung = 40 }
benutzen_text = "Du trinkst den Trank."
```

- **typ** (type): `waffe ruestung trank nahrung getraenk schluessel werkzeug schmuck behaelter sonstiges`
  (weapon, armour, potion, food, drink, key, tool, jewellery, container, other)
- **platz** (slot): `waffe schild kopf koerper haende beine fuesse hals ring umhang licht ruecken guertel`
  (weapon, shield, head, body, hands, legs, feet, neck, ring, cloak, light, back, belt)
- **eigenschaften** (properties): Here you may enter any numbers. `heilung` (healing) and
  `mana` make an item usable (it is consumed in the process),
  `schaden` (damage) and `ruestung` (armour) count in combat, values such as `staerke` (strength) increase the attribute
  as long as the item is worn. With hunger and thirst (chapter 21),
  `essen` fills you up and `trinken` quenches your thirst.
- **haende** (hands): This is how many hands are needed to hold it (weapon, shield,
  torch: default 1). A two-handed weapon has `haende = 2`. See chapter 22.

### Containers: bags, pouches and rucksacks

An item with `fassungsvermoegen` (capacity) is a container. What is inside weighs
`gewicht_reduktion` percent less. `vorlagen/gegenstaende.toml` contains
the templates `vorlage_behaelter` and `vorlage_rucksack`.

```toml
[[gegenstand]]
id   = "rucksack"
erbt = "vorlage_rucksack"
name = "ein Rucksack"
akkusativ = "einen Rucksack"
platz = "ruecken"           # can be worn (but does not have to be)
fassungsvermoegen = 40      # this much weight fits in
max_dinge         = 0       # at most this many things (0 = any number)
gewicht_reduktion = 25      # the content weighs 25 % less
nur_typen = []              # e.g. ["trank"] for a potion belt
dativ = ""                  # only needed with adjectives: "einer bestickten Tasche"
```

In the game: `stecke brot in rucksack` (put bread in rucksack), `stecke alles in rucksack` (put everything in),
`nimm brot aus rucksack` (take bread out), `nimm alles aus rucksack` (take everything out), `schau rucksack` (look at rucksack).
`inventar` shows the content of all containers. A filled container
cannot be dropped or sold. Containers cannot be put inside one another.

### Carrying capacity

Every character can only carry so much: `tragkraft_basis + strength ×
tragkraft_pro_staerke` (in `welt.toml`, default 40 + 3 per point of strength).
Everything counts: luggage, worn equipment and the content of containers,
minus their weight reduction. Anyone carrying too much can no longer pick up
or buy anything. With `tragkraft_basis = 0` and `tragkraft_pro_staerke = 0` there is
no limit.

---

## 9. Monsters

```toml
[[monster]]
id        = "wolf"
name      = "ein grauer Wolf"
akkusativ = "einen grauen Wolf"
schluesselwoerter = ["wolf"]
raumtext  = "Ein grauer Wolf schleicht knurrend umher."   # optional
beschreibung = "Ein magerer Wolf mit hungrigen Augen."
stufe        = 3             # level
lebenspunkte = 30            # hit points
mana         = 0
werte        = { staerke = 12, geschick = 14 }
fertigkeiten = { schwertkampf = 5 }
zauber       = ["feuerpfeil"]
aggressiv    = true          # attacks by itself
wandert      = true          # wanders around
wander_chance = 8            # percent per tick
sprueche = ["*heult.", "Grrr!"]   # * at the start = action instead of speech
sprech_chance = 5
beute = [ { gegenstand = "wolfspelz", chance = 75 } ]   # loot
```

Monsters are created in the rooms that name them under `monster = [...]`.
Every `zuruecksetzen_minuten`, missing monsters and items are
replenished.

---

## 10. NPCs and conversations

Every NPC has its **own file** in `daten/npcs/`, for example
`daten/npcs/wirt.toml`, with exactly one `[npc]`. It has all the fields of a
monster, plus conversations:

```toml
[npc]
id        = "wirt"
name      = "der Wirt"
akkusativ = "den Wirt"
schluesselwoerter = ["wirt", "bodo"]
beschreibung = "Bodo, der Wirt, ist ein freundlicher, rundlicher Mann ..."

[npc.gespraech]
begruessung = "Willkommen im Goldenen Eber, {spieler}!"
beruf       = "Ich bin der Wirt hier, seit zwanzig Jahren schon."
aufgabe     = "Im Keller treiben sich Ratten herum ..."
name        = "Bodo heiße ich."
neuigkeiten = ["Man munkelt ...", "Die Krämerin hat neue Seile."]   # list = random
ort         = "Du bist im Goldenen Eber."
abschied    = "Komm bald wieder, {spieler}!"
unbekannt   = ["Davon weiß ich nichts.", "*zuckt mit den Schultern."]

[[npc.thema]]
woerter = ["ratten", "keller"]
antwort = "Die Viecher fressen mir den Käse weg!"
```

You place it in a room with `npcs = ["wirt"]`.

**The game recognises the standard questions itself**, no matter how the player phrases them (in German):

| Field         | is triggered, for example, by                                   |
|---------------|-----------------------------------------------------------------|
| `begruessung` (greeting) | hallo, hi, moin, servus, guten Tag                   |
| `beruf` (profession) | was ist dein Beruf, was machst du, wer bist du (what is your profession, what do you do, who are you) |
| `aufgabe` (task) | hast du eine Aufgabe für mich, Auftrag, kann ich helfen, Arbeit für mich (do you have a task for me, job, can I help, work for me) |
| `name`        | wie heißt du, dein Name (what is your name)                     |
| `neuigkeiten` (news) | was gibt es Neues, Gerüchte, Klatsch (what's new, rumours, gossip) |
| `ort` (place) | wo bin ich, was ist das hier (where am I, what is this place)   |
| `abschied` (farewell) | tschüss, auf Wiedersehen, bis bald                      |

Your own topics (`[[npc.thema]]`) take precedence. In answers, the game replaces
`{spieler}` with the name of the person asking and `{name}` with that of the NPC. An
answer that begins with `*` is an action ("*nickt." (*nods.)).

**This is how players talk to NPCs:**

- `sage hallo` (say hello): If there is only one NPC in the room, it answers if it knows something about it.
- `sage wirt, wie spät ist es?` (say innkeeper, what time is it?): Anyone addressed by name always
  answers, if need be with `unbekannt`.
- `frage wirt nach ratten` (ask innkeeper about rats)
- `rede mit wirt` (talk to innkeeper): greeting and a list of the topics you can ask about.

---

## 11. Combat, levels and death

Combat takes place **in real time, without rounds**. Every attack has a
**recovery time**: with a dagger you strike every 1.3 seconds, with a
heavy axe only every 4 seconds but much harder. Monsters act at their
own pace. Moving, drinking potions, talking and casting spells is possible at any time. You just
cannot simply leave the room; for that you have to **flee**.
There is no combat against other players.

### For players

| Command                 | Effect                                                          |
|-------------------------|------------------------------------------------------------------|
| `toete <monster>`       | attack; after that it continues automatically (can be switched off in the player's book) |
| `schaetze <monster>`    | How dangerous is it compared with you?                           |
| `ausweichen`            | dodge: for 2.5 seconds attacks hit much less often (costs stamina) |
| `haltung <type>`        | stance: `angriffslustig` (aggressive: more damage, take more), `ausgewogen` (balanced), `defensiv` (defensive) |
| `flieh`                 | flee in a random direction; does not always work                 |
| `stopp`                 | stop attacking                                                   |
| `steigere <attribute>`  | distribute points from levelling up, e.g. `steigere staerke`     |
| `wiederbeleben <name>`  | bring back a dead fellow player                                  |
| `aufgeben`              | when dead, wake up in the temple immediately                     |

The prompt shows hit points (LP), mana (MP), stamina (AP) and the condition
of the opponent: `LP 80/100 MP 50/50 AP 85/100 [Eine fette Ratte: schwer verletzt]` (badly injured).

**This is how it is calculated:**
- **Hits:** dexterity, the weapon's skill and the level difference count.
- **Damage:** weapon damage plus strength and skill, minus the opponent's armour.
- **Recovery time:** high dexterity shortens it.
- **Stamina:** every attack costs some. Anyone who is exhausted hits more weakly and takes longer.
- **Combat spells:** the effect `schaden` (damage) hits monsters. Intelligence strengthens it.
- **Practice:** using a weapon increases its skill.

### Levels and experience

For defeated monsters there are experience points, for everyone who
fought along. With every new level you get more hit points, mana and
stamina, are fully healed and receive points that you distribute to the attributes with
`steigere`. The skills additionally increase through use.

### Death and revival

Anyone who dies remains lying lifeless. All players learn where someone needs
help. Within 5 minutes, another player in the same place can enter
`wiederbeleben <name>`, and the game continues there. Otherwise, or immediately
with `aufgeben`, you wake up in the temple. Nothing is lost. As long as you
are dead, you can only talk, look and give up.

### Settings in welt.toml

```toml
[kampf]
auto_angriff         = true
waffenlos_schaden    = 2
waffenlos_erholung   = 2.5      # seconds
zauber_erholung      = 2.0
ausdauer             = 100
ausdauer_pro_angriff = 5
ausdauer_erholung    = 3        # per tick
ep_basis             = 100      # experience for level 2: 100, then 283, 520 ...
ep_faktor            = 1.5
lp_pro_stufe         = 10
mp_pro_stufe         = 5
ausdauer_pro_stufe   = 5
punkte_pro_stufe     = 2
wiederbelebung_raum  = "tempel"
tod_wartezeit        = 300      # seconds in which others can help
wiederbelebung_lp_prozent = 50
tod_ep_verlust_prozent    = 0   # later e.g. 10
tod_gegenstaende     = "behalten"   # keep; or "fallen_lassen" (drop)
monster_erholung_prozent  = 5
```

### Weapons and armour

```toml
[[gegenstand]]
id    = "kurzschwert"
platz = "waffe"
eigenschaften = { schaden = 6, staerke = 1 }   # staerke = bonus as long as it is worn
erholung   = 2.0             # seconds between two attacks
fertigkeit = "schwertkampf"  # is used and practised

[[gegenstand]]
id    = "holzschild"
platz = "schild"
eigenschaften = { ruestung = 3 }   # subtracts 3 from every hit
```

### Monsters in combat

```toml
aggressiv  = true                   # attacks by itself
schaden    = 8                      # if not given: 2 + 2 * level
ruestung   = 1
erholung   = 2.8                    # seconds between two attacks
angriffe   = ["beißt", "springt"]  # "Der Wolf beißt dich."
erfahrung  = 120                    # if not given: from level and hit points
todestext  = "*jault auf und bricht zusammen."
zauber     = ["feuerpfeil"]         # combat spells if there is enough mana
angreifbar = false                  # e.g. for peaceful animals (NPCs: default)
```

Admins can use `erfahrung <player> <amount>` to give experience for testing.

If a monster has a body type (`koerper = "wolf"`, chapter 22), it attacks with
its body parts – e.g. "Ein grauer Wolf beißt dich!" (A grey wolf bites you!) with its mouth or
"… schlägt mit der Pfote nach dir" (… swipes at you with its paw). The `angriff` and
`schaden` details of the body parts then apply instead of `angriffe`.

### Corpses

Defeated opponents leave a corpse. It lies in the room for a few minutes with
the loot inside. Players: `schau leiche` (look at corpse; also shows what is inside),
`nimm alles aus leiche` (take everything from corpse), `nimm pelz aus leiche` (take fur), plus `riech leiche` (smell),
`taste leiche` (touch) and the details. After that it decays; whatever was still inside falls
to the ground.

```toml
[monster.leiche]
name      = "der Kadaver eines Wolfs"       # empty = "die Leiche von ..."
akkusativ = "den Kadaver eines Wolfs"
dativ     = "dem Kadaver eines Wolfs"       # for "nimm alles aus ..."
bodentext = "Der Kadaver eines grauen Wolfs liegt im Laub."
beschreibung = "Der Wolf liegt ausgestreckt da ..."
geruch    = "Nasses Fell und Blut."
gefuehl   = "Das Fell ist rau und noch ein wenig warm."
minuten   = 5                               # empty = [kampf] leichen_minuten
verwest   = "Vom Wolf bleiben nur ein paar Knochen."
# aktiv = false                             # this monster leaves no corpse

[monster.leiche.details.fell]                # details as for rooms, with sub-details
text    = "Grau, struppig und an der Flanke aufgerissen."
woerter = ["pelz"]

[monster.leiche.details.fell.details.wunde]
text = "Eine tiefe Wunde – hier hat dein letzter Hieb getroffen."
```

The monster's body parts (mouth, paws …) can also be looked at on the
corpse. In `[kampf]` there are:

- `leichen_minuten = 5`: this is how long a corpse remains (0 = no corpses)
- `beute_in_leiche = true`: false = the loot falls to the ground as before
- `pluendern_sekunden = 60`: for this long, only whoever defeated the opponent
  may loot (0 = everyone immediately). Builders and admins always may.

Corpses survive a server restart: they are saved with the players
(`spieler/leichen.json`) and are there again afterwards.

---

## 12. Adapting commands, gestures and your own commands

All commands can be adapted without programming. The files are in the
folder `daten/befehle/` (alternatively a single file `daten/befehle.toml`).
The easiest way is in the world editor in the area *⌨ Befehle*.

### Changing built-in commands (`befehle/anpassungen.toml`)

```toml
[befehl.toete]
woerter = ["toete", "attacke", "kill", "k"]  # replaces all words, the first is the main name
rolle   = "spieler"                          # spieler, baumeister or admin
aktiv   = true                               # false = switched off
hilfe   = "Angreifen"                        # text in the help
syntax  = "toete <monster>"
```

The names of all commands (`toete`, `schau`, `nimm` …) are shown by the world editor in the
area *Befehle*, and in the game by `hilfe <command>`. The help in the game is generated
automatically from these details: renamed, switched-off and new commands
appear there correctly straight away. The check reports if a word is assigned
twice or clashes with a direction (`n`, `o` …).

### Gestures (`befehle/gesten.toml`)

```toml
[[geste]]
woerter     = ["winke", "winken"]
hilfe       = "Winken oder jemandem zuwinken"
selbst      = "Du winkst fröhlich."              # winke
andere      = "{name} winkt fröhlich."
selbst_ziel = "Du winkst {ziel_dativ} zu."       # winke bert / winke wirt
ziel        = "{name} winkt dir zu."
andere_ziel = "{name} winkt {ziel_dativ} zu."
```

`{name}` is whoever makes the gesture. `{ziel}` is the target in the accusative ("den
Wirt"), `{ziel_dativ}` in the dative ("dem Wirt"). You enter the dative for NPCs and
monsters with `dativ = "dem Wirt"`. With `rolle`, a gesture can also apply only to
builders or admins; with `aktiv = false` it is switched off.

### Your own commands (`daten/eigene_befehle/`)

Your own commands work like gestures but can do more: they check
conditions and have effects. In the world editor they are under
📚 Inhalte → *Eigene Befehle*. An example:

```toml
[[befehl]]
id          = "beten"
woerter     = ["bete", "beten"]
hilfe       = "Im Tempel beten (heilt ein wenig)"
raeume      = ["tempel"]                 # only here
nicht_hier  = "Zum Beten solltest du in den Tempel gehen."
abklingzeit = 60                         # seconds until the next time
selbst      = "Du kniest nieder und sprichst ein leises Gebet."
andere      = "{name} kniet nieder und betet leise."
lp          = 15                         # heals 15 hit points
```

**Conditions** (all optional):

| Field | Meaning |
|------|-----------|
| `raeume`, `gebiete` | only in these rooms or areas; `nicht_hier` = message otherwise |
| `braucht` | you must have these items with you (they are kept) |
| `nimm` | these items are consumed |
| `mindest_stufe`, `gilde`, `beruf` | level, guild or profession required |
| `fertigkeit`, `fertigkeit_stufe` | a skill from a certain level |
| `mana_kosten`, `ausdauer_kosten`, `kosten` | costs mana, stamina or money (smallest coin) |
| `abklingzeit` | seconds until it can be used again |
| `nicht_im_kampf` | `true` = not in the middle of combat |
| `nur_draussen` | not in houses and caves |
| `tageszeiten`, `jahreszeiten`, `wetter` | only then (times of day, seasons, weather), e.g. `["nacht"]`, `["winter"]`, `["klar"]`; `nicht_jetzt` = message otherwise (chapter 23) |
| `rolle`, `aktiv` | as for gestures |

**Texts:** `selbst`, `andere`, `selbst_ziel`, `ziel`, `andere_ziel` as for
gestures. In addition there is `{rest}`: everything typed after the command.

**Chance:** `chance = 30` means: works in 30 out of 100 cases. Otherwise
`misserfolg` and `misserfolg_andere` show the text. Costs are also due in the case of
failure.

**Effects** (only on success):

| Field | Meaning |
|------|-----------|
| `lp`, `mp`, `ausdauer` | heals (or harms, with a minus) |
| `essen`, `trinken` | fills you up or quenches your thirst (chapter 21), e.g. at a well |
| `geld`, `erfahrung` | gives money or experience points |
| `gib` | you receive these items |
| `teleport` | moves you to this room |
| `zauber` | places the effects of this spell on yourself, without costs (e.g. a shield) |
| `befehle` | then run further commands, e.g. `["sage Hallo {rest}", "winke {rest}"]` |

**With an item:** A command can refer to an item,
e.g. "fuehre schwert" (wield sword). With `gegenstand_typen` it only works with certain types:

```toml
[[befehl]]
id                  = "fuehren"
woerter             = ["fuehre", "fuehren"]
syntax              = "fuehre <waffe>"
gegenstand_typen    = ["waffe"]          # waffe, ruestung, trank, nahrung, getraenk ...
gegenstand_ort      = "dabei"            # dabei (default), inventar, angelegt, raum
mit_gegenstand      = "anlegen"          # anlegen, ausziehen, benutzen, verbrauchen, fallenlassen, nehmen
ohne_gegenstand     = "Welche Waffe willst du führen?"
falscher_gegenstand = "{ding} ist keine Waffe."
selbst              = "Du nimmst {ding_akk} fest in die Hand."
andere              = "{name} nimmt {ding_akk} fest in die Hand."
```

`gegenstand_ort`: with you, inventory, worn, room. `mit_gegenstand`: put on, take off, use, consume, drop, take.

In the texts, `{ding}` stands for the item ("ein Schwert"), `{ding_akk}`
for the accusative and `{ding_dativ}` for the dative. If there is a text of its own
in `selbst`, the built-in message ("Du legst … an.") is omitted. Whether putting it on
works (free slot, free hand) is checked beforehand – otherwise the
command costs nothing and shows no text.

Your own commands are in the help under *Besondere Befehle* (Special commands). If a command calls itself
via `befehle`, this is skipped. A quest can have a
step `art = "befehl"`: `ziel` is then the ID of your own command,
e.g. "Bete dreimal im Tempel" (Pray three times in the temple; `anzahl = 3`).

---

## 13. Skills

```toml
[[fertigkeit]]
id        = "heilkunde"
name      = "Heilkunde"
kategorie = "zauberei"         # for grouping
attribut  = "weisheit"         # matching basic attribute from [start.werte]
max_stufe = 100
lernchance = 20                # percent: chance of +1 each time it is used
voraussetzungen = []           # other skills that are required first
beschreibung = "Wunden heilen."
```

---

## 14. Spells and combat techniques

You cast spells with `zaubere <name> [target]`. You use **combat techniques** (`typ = "technik"`)
with `spezial <name> [target]`. Both are in `daten/zauber/` and
work the same way. The difference: a technique can contain a strike with the
weapon (`waffen_faktor`), and it usually costs stamina instead of mana.
`zauber` shows both. Without a target, an attack hits the current opponent.

```toml
[[zauber]]
id   = "kleine_heilung"
name = "Kleine Heilung"            # players type: zaubere kleine heilung
schluesselwoerter = ["heilung"]    # or: zaubere heilung
typ           = "zauber"           # zauber | technik
mana_kosten   = 10
ausdauer_kosten = 0
ziel          = "spieler"          # selbst (self) | spieler (player) | gegner (opponent) | raum (room)
fertigkeit    = "heilkunde"        # required skill (optional, is practised)
mindest_stufe = 1
abklingzeit   = 0                  # seconds until the next time
gilde         = ""                 # only for members of this guild (optional)
wirkungen = [ { art = "heilen", wert = 20 } ]
text_selbst = "Du heilst {ziel}."
text_ziel   = "{name} heilt dich."
text_raum   = "{name} spricht eine Heilformel."
text_ende   = ""                   # when an effect with a duration ends
```

**Effects that work immediately:**

| art         | means                                     | details                |
|-------------|-------------------------------------------|------------------------|
| `heilen`    | gives hit points                          | `wert`                 |
| `mana`      | gives mana                                | `wert`                 |
| `ausdauer`  | gives stamina                             | `wert`                 |
| `schaden`   | hits an opponent                          | `wert`                 |
| `betaeuben` | stun: the opponent cannot attack for this long | `wert` = seconds  |
| `teleport`  | takes the target to a room                | `raum = "id"`          |

**Effects with a duration** (shields and boosts, `dauer` in seconds):

| art        | means                                            |
|------------|--------------------------------------------------|
| `schild`   | absorbs `wert` damage, then it breaks            |
| `ruestung` | `wert` additional armour                         |
| `bonus`    | `wert` more on `attribut`, e.g. `attribut = "staerke"` |
| `kraft`    | `wert` percent more damage                       |
| `tempo`    | `wert` percent faster attacks                    |
| `heilen`, `mana`, `ausdauer` with `dauer` | work every `intervall` seconds (default 3) |
| `schaden` with `dauer` (against opponents) | poison: damage every `intervall` seconds |

```toml
[[zauber]]
id   = "schutzschild"
name = "Schutzschild"
mana_kosten = 15
wirkungen = [ { art = "schild", wert = 30, dauer = 90 } ]
text_ende = "Der schimmernde Schild um dich verblasst."

[[zauber]]
id   = "wuchtschlag"
typ  = "technik"                   # spezial wuchtschlag
name = "Wuchtschlag"
ziel = "gegner"
ausdauer_kosten = 15
abklingzeit     = 8
waffen_faktor   = 1.8              # weapon damage times 1.8
```

Anyone who casts a spell again refreshes the effect. Two identical
effects do not add up. With `wirkungen` you see in the game what is currently
in effect and for how much longer.

For spells on an opponent, `schaden` and `betaeuben` act on the opponent,
all other effects on the caster. This makes "Lebensraub" (life drain)
possible, for example: damage to the opponent and healing for yourself.

A spell may have several effects. In texts, the driver inserts the caster for
`{name}`, the target for `{ziel}` and the name
of the spell for `{zauber}`. Casting practises the associated skill.

### Only for guilds

With `gilde = "..."`, a spell or a technique belongs to a guild: only its
members can learn and use it. **Combat techniques exist only for
guilds** (`techniken_nur_gilden = true` in `welt.toml`, which is the default).
Every technique then needs a `gilde`. Nobody can use a technique without a guild,
and the check shows a note.
In the sample world, the mages are a guild (Magister Orelius in the
mages' tower; Feuerpfeil (fire arrow), Schutzschild (protective shield), Eissplitter (ice shard)); the techniques belong to the
Bund der Krieger (League of Warriors; Hauptmann Brandt at the north gate).

### Readiness: spells and techniques in the auto-attack

In combat, you automatically continue attacking after `toete <monster>`. With
`bereite <no.|name>` you define what the auto-attack uses instead of a normal
strike:

- **Spells** only with a worn **magic wand**: an item with
  `eigenschaften = { zauberstab = 1 }`.
- **Techniques** without a special item.
- Only what works against opponents (`ziel = "gegner"`) and matches your own
  guild is possible.
- If mana or stamina is missing or the cooldown is still running, you strike
  normally. As soon as it is possible again, the spell or technique is used.
- `bereite` shows the list, `bereite nichts` switches it off. The prompt
  shows what is ready, e.g. `[Feuerpfeil]`.

Players learn spells and techniques from teachers (chapter 18), through
rewards for quests (chapter 20), via their race or guild (chapter 19)
or from the beginning (`zauber` in `[start]`).

---

## 15. Roles: player, builder, admin

Every character has one of three roles:

| Role           | may                                                             |
|----------------|-----------------------------------------------------------------|
| **Spieler** (player) | play                                                       |
| **Baumeister** (builder) | additionally build and test the world, sees IDs and technical values |
| **Admin**      | additionally assign roles, kick players, make announcements      |

The role is saved in the player file. An admin assigns it in the game:

```
rolle bert baumeister
```

This also works if Bert is not online at the moment. In `welt.toml`
you define who is **at least** admin or builder. This way there is always
a first admin:

```toml
admins     = ["Areadox"]
baumeister = ["Lina"]
```

Builders and admins are marked in `wer` and in the score.

### Builder commands

| Command                        | Effect                                       |
|--------------------------------|----------------------------------------------|
| `neuladen`                     | read in all files again; in case of errors the old world stays active |
| `pruefen`                      | check files without loading them             |
| `wo`                           | ID, coordinates and file of the current room |
| `springe <room-id>`            | jump to a room                               |
| `erschaffe <item-id>`          | put an item into the inventory               |
| `beschwoere <monster-id>`      | bring a monster or NPC into the room         |
| `liste raeume` (etc.)          | list everything of one kind                  |
| `zuruecksetzen`                | replenish monsters and items immediately     |

Builders also see the IDs after room names. `schau` shows them
technical values as well as sub-details and senses of a detail.

### Admin commands

| Command                           | Effect                                  |
|-----------------------------------|-----------------------------------------|
| `rolle <player> spieler\|baumeister\|admin` | assign a role (also offline)  |
| `rauswerfen <player> [reason]`    | kick a player from the server           |
| `verkuende <text>`                | message to everyone                     |
| `lehre <player> <id> [level]`     | teach a skill or spell                  |
| `erfahrung <player> <amount>`     | give experience (for testing)           |
| `gebegeld <player> <amount>`      | give money (for testing)                |
| `speichernalle`                   | save all players immediately            |

---

## 16. If something is wrong

The driver checks everything when loading and reports errors with file and place, often with
a suggestion:

```
✗ [raeume/dorf.toml] Raum 'taverne': Monster 'wird' gibt es nicht. Meintest du 'wirt'?
```

(Room 'taverne': monster 'wird' does not exist. Did you mean 'wirt'?)

**Errors** prevent loading. **Warnings** (for example a room that
cannot be reached) are only notes.

Player characters are saved in the folder `spieler/`, one file per character.

---

## 17. MUD clients and protocols

You can play with any telnet program. It is better with a
MUD client such as **Mudlet**, **TinTin++**, **MUSHclient** or
**Blightmud**. RMengine recognises by itself what the client can do when connecting.
You do not have to set anything.

| Protocol  | What it brings                                                        |
|-----------|-----------------------------------------------------------------------|
| NAWS      | The client reports its window width, and texts are wrapped to fit.    |
| TTYPE/MTTS| The client states its name (admins see it with `wer`).                |
| EOR / GA  | Marks the end of the prompt so that the client recognises it reliably. |
| CHARSET   | UTF-8 for umlauts. Old clients get ISO-8859-1 on request.             |
| MCCP2     | Compression: considerably less data traffic                           |
| GMCP      | Data in the background for health bars, automapper and chat window    |
| MSDP      | the same for clients that use MSDP instead of GMCP                    |
| MSSP      | Information for MUD directories (name, number of players, uptime …)   |

The **player's book** shows under "Dein Programm" (Your client) which client was recognised
and which protocols are running. With `spielerbuch breite auto` (default), the
line width adapts to the window; with `spielerbuch breite 80` it is fixed.

### GMCP packages (for scripts in Mudlet & co.)

| Package             | When                       | Content                                                   |
|---------------------|----------------------------|-----------------------------------------------------------|
| `Char.Name`         | when logging in            | `name`, `fullname`                                        |
| `Char.Vitals`       | on change, before the prompt | `hp`, `maxhp`, `mp`, `maxmp`, `ep`, `maxep` (LP, MP, AP) |
| `Char.Status`       | on change, before the prompt | `name`, `level`, `xp`, `xp_next`, `free_points`, `gold`, `race`, `guild`, `role`, `dead`, `enemy`, `enemy_health` (percent) |
| `Room.Info`         | for every room             | `num`, `id`, `name`, `area`, `environment`, `x`, `y`, `z`, `coords`, `map`, `exits` (`{"n": 12345, ...}`) |
| `Comm.Channel.Text` | for `sage` and `rufe`      | `channel` (`say`/`shout`), `talker`, `text`               |
| `Core.Ping`         | on request                 | response to the client's ping                             |

`num` is a fixed number calculated from the room ID. It stays
the same as long as you do not change the ID, and this is how the automapper recognises the room
again. `area` is the room's `gebiet`, `environment` the terrain type.
Directions in `exits`: `n ne e se s sw w nw u d in out`.

### MSDP variables

`CHARACTER_NAME`, `SERVER_ID`, `SERVER_TIME`, `HEALTH`, `HEALTH_MAX`, `MANA`,
`MANA_MAX`, `MOVEMENT`, `MOVEMENT_MAX`, `LEVEL`, `MONEY`, `EXPERIENCE`, `EXPERIENCE_MAX`,
`EXPERIENCE_TNL`, `OPPONENT_NAME`, `OPPONENT_HEALTH`, `OPPONENT_HEALTH_MAX`,
`ROOM`, `ROOM_NAME`, `ROOM_VNUM`, `ROOM_AREA`, `ROOM_TERRAIN` and `ROOM_EXITS`.
The commands `LIST`, `REPORT`, `UNREPORT`, `SEND` and `RESET` are understood.
Values ordered with `REPORT` are sent automatically as soon as they change.

### Entry in MUD directories (MSSP)

Directories such as mudverse.com or Grapevine query the server via MSSP.
RMengine sends name, number of players, uptime, number of rooms and the protocols
itself. You enter further details in `welt.toml`:

```toml
[mssp]
GENRE    = "Fantasy"
GAMEPLAY = "Adventure"
STATUS   = "Alpha"
HOSTNAME = "mud.example.de"
WEBSITE  = "https://..."
```

---

## 18. Money, merchants and teachers

Every character has money. Money comes:

- from monsters: `geld = 5` or `geld = [2, 8]` (randomly from 2 to 8). If
  several fought together, it is shared.
- as a reward for quests (chapter 20)
- when selling to merchants

`geld` and `sp` show how much you have.

### Currency and coins (`[geld]` in welt.toml)

A currency can consist of several coins, e.g. gold, silver and copper:

```toml
[geld]
anzeige = "lang"        # "lang" = 14 Gold 7 Silber 5 Kupfer, "kurz" = 14G 7S 5K

[[geld.einheiten]]
name     = "Gold"
mehrzahl = "Gold"       # plural; empty = same as the name
kurz     = "G"
wert     = 100          # 1 gold = 100 copper

[[geld.einheiten]]
name = "Silber"
kurz = "S"
wert = 10

[[geld.einheiten]]
name = "Kupfer"
kurz = "K"
wert = 1                # the smallest coin – exactly one must have the value 1
```

**Important:** All amounts of money in the data (`wert` of items, `preis`
for teachers, guilds and professions, `geld` for monsters, rewards and
starting money) are in the **smallest coin**. `wert = 1475` is shown in the game as
"14 Gold 7 Silber 5 Kupfer". Any number of levels is possible
(e.g. platinum = 1000).

If `[geld]` is missing, there is only one coin with the name from `waehrung = "Gold"`
in `[welt]` – so older worlds continue to run unchanged. Anyone introducing coin
levels has to convert their prices accordingly (e.g. everything times 10 or
times 100).

In the world editor (📚 Inhalte → 💰 Geld und Währung), a preview shows what
amounts look like, and next to every price field is the amount in coins
(e.g. `250` = 2 Gold 5 Silber).

### What the lists look like (`[darstellung]` in welt.toml)

Merchant lists, score and player's book come in several styles:

```toml
[darstellung]
haendler    = "kategorien"  # einfach | tabelle | pergament | kategorien
spielstand  = "beides"      # einfach | bogen | kompakt | beides
spielerbuch = "buch"        # einfach | buch | schalter
rahmen      = "unicode"     # unicode = ╔═╗ frame, ascii = +-+ (for old clients)
inventar    = "figur"       # einfach | figur
```

With the inventory as a figure (`i`) you see something like this:

```
                      ___                     Waffen
                     /   \ Lederhelm          Dolch
                     |   |
                     \___/                    Essen
                   ___/ \___                  Laib Brot
            Fackel/         \
                 / /|     |\ \                Sonstiges
     Kurzschwert/ / |     | \ \  Holzschild   Landkarte
                 /  |     |  \
                    |  _  |
                    / / \ \
                   / /   \ \
                 _/ /     \ \_
                |__/       \__|
Gewicht 12/70   Geld: 45 Gold 3 Silber
```

You can draw the figure yourself: `figur = '''...'''` (with three single
quotation marks; backslashes then stay as they are). Where the names
go is defined by `[[darstellung.figur_plaetze]]`:

```toml
[[darstellung.figur_plaetze]]
platz       = "waffe"     # waffe, schild, kopf, koerper, haende, beine, fuesse, hals, ring, umhang, licht, ruecken, guertel
zeile       = 7           # line, from 0 = top line of the figure
spalte      = 15          # column, from 0
ausrichtung = "rechts"    # links (left): name begins at the column, rechts (right): name ends there
```

In the world editor (🎨 Darstellung), *Eingebaute Figur übernehmen* (Adopt built-in figure) puts the
built-in figure including slots into the fields – you can then change it and
see the effect immediately in the preview. Worn items without a place on the figure
are in the list under "Angelegt" (Worn).

| Style         | Appearance                                                      |
|---------------|-----------------------------------------------------------------|
| `tabelle`     | goods as a table with number, name and price                    |
| `pergament`   | shop with sign and decorated header and footer lines            |
| `kategorien`  | like table, but sorted by weapons, armour, potions …, with short details (+LP, damage …) |
| `bogen`       | score with frame, bars and all sections                         |
| `kompakt`     | score in a few lines                                            |
| `beides`      | `sp` compact, `sp voll` whole sheet                             |
| `buch`        | player's book as a book with sections                           |
| `schalter`    | player's book as a list with [x] switches                       |
| `figur` (inventory) | worn things are on a figure, everything else next to it sorted by type |

If the player's window is too narrow, the display falls back to
`einfach` (simple) by itself. Clients without UTF-8 automatically get ASCII frames.
With `schau <no.>` you take a closer look at an article from the merchant's list.

In the world editor (📚 Inhalte → 🎨 Darstellung) you can select the styles
and immediately see a coloured preview, as in the game; a slider
sets the window width.

### Merchants

An NPC becomes a merchant with `[npc.haendler]`. The prices depend on the
`wert` of the items.

```toml
[npc.haendler]
waren           = ["brot", "heiltrank", "fackel"]   # sells these (unlimited)
ankauf          = true          # buys? (default: yes)
ankauf_typen    = ["waffe"]     # only these types (empty = everything)
verkauf_prozent = 100           # selling price in % of the value
ankauf_prozent  = 50            # pays half the value
laden           = "Gretas Krämerladen"  # name above the list (optional)
```

Players: `waren` (show the goods, numbered), `kaufe brot` (buy bread) or `kaufe 2`
(number from the list), `kaufe 3 brot` or `kaufe 3 2` (three times),
`verkaufe pelz` (sell fur).

### Teachers

An NPC teaches skills and spells with `[[npc.lehrt]]`:

```toml
[[npc.lehrt]]
id    = "schwertkampf"   # skill: every lesson +1 level
preis = 50               # per lesson (smallest coin)
bis   = 20               # up to level 20 at most

[[npc.lehrt]]
id    = "wuchtschlag"    # spell or technique: learn once
preis = 400
stufe = 2                # from player level 2
gilde = ""               # only for members of this guild (optional)
```

Players: `waren` also shows what is taught. You learn with
`lerne schwertkampf` or with the number from the list (`lerne 1`).
Prerequisites of skills are checked.

**Watch out with TOML:** Fields of the NPC (such as `gilde = "..."`) must come **before** the
first `[[npc.lehrt]]` or `[npc.haendler]`. Otherwise they belong to the
teaching or the merchant. The world editor takes care of this by itself.

---

## 19. Races, guilds and professions

### Races (`daten/rassen/`)

If there are races, every new character chooses one when it is created
(`info elf` shows details). Older characters can choose once afterwards with `rasse <name>`.

```toml
[[rasse]]
id   = "zwerg"
name = "Zwerge"
beschreibung = "Klein, zäh und stur."
werte        = { staerke = 2, geschick = -1 }  # additions to the basic attributes
lebenspunkte = 20                              # more (or fewer) LP, MP, AP
mana         = -10
ausdauer     = 0
fertigkeiten = { schwertkampf = 3 }            # from the beginning
zauber       = []
waehlbar     = true                            # false = cannot be chosen
```

### Guilds (`daten/gilden/`) and professions (`daten/berufe/`)

You are in at most **one guild** but can have several **professions**
(`max_berufe` in `welt.toml`). You join with an NPC who is
responsible for it:

```toml
[npc]
id    = "priesterin"
gilde = "lichtorden"     # admits to this guild
beruf = ""               # or to a profession
```

```toml
[[gilde]]
id    = "lichtorden"
name  = "Orden des Lichts"
beschreibung   = "Heiler und Hüter."
aufnahme_stufe = 2               # from level
preis          = 10              # admission fee
rassen         = []              # only these races (empty = all)
titel          = "vom Orden des Lichts"   # is set as the title
mana           = 15              # additions as for races
fertigkeiten   = { heilkunde = 5 }
zauber         = ["lebensquell"]
aufnahme_text  = "Möge das Licht dich leiten."
```

Professions have the same fields (`[[beruf]]`).

Players: `beitreten` (join, at the NPC), `austreten gilde` (leave guild) or `austreten <profession>`,
`gilde` (own guild and who from it is playing right now), `beruf`, `rasse`.

This is the **foundation** that you can build on:

- teachers only for members: `gilde = "..."` at `[[npc.lehrt]]`
- spells and techniques only for members: `gilde = "..."` at the spell
- quests only for members: `gilde = "..."` at the quest

Making things in professions (crafting) is not built in yet.
But the professions already give their skills.

---

## 20. Tasks and quests

Tasks (small, often repeatable) and quests (larger stories) are in
`daten/quests/`. An NPC offers them:

```
> sage hast du eine aufgabe für mich?
Der Wirt sagt: „Im Keller wimmelt es von Ratten! ...“
(Quest: Die Rattenplage – annehmen mit annehmen die rattenplage)
> annehmen
> aufgaben                 (shows all tasks and the progress)
...
> rede mit wirt            (or: abgeben)
*** Quest erledigt: Die Rattenplage ***
```

```toml
[[quest]]
id     = "rattenplage"
name   = "Die Rattenplage"
art    = "quest"             # "aufgabe" (task) or "quest"
geber  = "wirt"              # NPC who offers and accepts it
beschreibung = "Im Keller treiben sich Ratten herum."
angebot   = "Wenn du mir drei Ratten vom Hals schaffst, lohnt es sich."
annahme   = "Wunderbar! Die Falltür ist hinter der Theke."
abschluss = "Endlich Ruhe im Keller!"
mindest_stufe   = 1
voraussetzungen = []         # other quests that must be completed first
gilde           = ""         # only for members
wiederholbar    = false      # repeatable
abgabe          = true       # false = done as soon as all steps are completed

[[quest.schritte]]           # are completed in order
art    = "besuchen"
ziel   = "keller"

[[quest.schritte]]
art    = "toeten"
ziel   = "ratte"
anzahl = 3
text   = "Besiege 3 Ratten"  # appears in the quest log (otherwise automatic)

[quest.belohnung]            # reward
erfahrung    = 60
geld         = 25
gegenstaende = ["heiltrank"]
fertigkeiten = { orientierung = 2 }   # increase by this many levels
zauber       = []
titel        = ""
```

**Types of steps:**

| art        | completed when ...                                           |
|------------|--------------------------------------------------------------|
| `toeten`   | you have defeated `anzahl` monsters with the ID `ziel`       |
| `bringen`  | you hand in `anzahl` items `ziel` to the NPC `an` (empty = giver) |
| `besuchen` | you enter the room `ziel`                                    |
| `sprechen` | you talk to the NPC `ziel`                                   |
| `befehl`   | you use your own command `ziel` `anzahl` times (chapter 12)  |
| `skript`   | a script calls `s:fortschritt(ziel)` (chapter 24)            |

Players: `aufgaben` (tasks), `aufgaben erledigt` (completed), `annehmen [no.|name]` (accept), `abgeben` (hand in),
`abbrechen <no.|name>` (cancel). To hand in, it is also enough to talk to the giver.

---

## 21. Hunger and thirst

It is switched on in `welt.toml` (default: off):

```toml
[ernaehrung]
aktiv              = true
max_essen          = 100
max_trinken        = 100
essen_pro_minute   = 1.0     # from full to empty: 100 minutes
trinken_pro_minute = 1.5
hungrig_ab         = 30      # below this: "hungrig" (hungry)
durstig_ab         = 30
schaden_pro_minute = 2       # loss of LP per minute at 0 (you cannot die from it)
ohne_erholung      = true    # at 0 no recovery of LP and mana
nahrung_standard   = 25      # food without details
getraenk_standard  = 30      # drinks without details
nur_spieler        = true    # builders and admins do not get hungry
```

- **Food** (`typ = "nahrung"`) fills you up, **drinks** (`typ = "getraenk"`)
  quench your thirst. How much is defined at the items:
  `eigenschaften = { essen = 40 }` or `{ trinken = 50 }`. Potions can
  have `trinken` too.
- Players eat and drink with `iss brot` and `trinke wasser` (or `benutze`).
  Anyone who is full cannot get anything else down.
- If you become hungry or thirsty, a message appears, and the prompt shows
  `[hungrig]` or `[durstig]`. `sp` always shows the state.
- Your own commands can fill you up with `essen` and `trinken` – e.g. drawing water at
  a well (example: `schoepfe` on the village square).
- For scripts: GMCP `Char.Vitals` then contains `food`, `maxfood`, `drink`, `maxdrink`.

---

## 22. Body types and body parts

A body type defines which body parts a being has (`daten/koerper/`).
Races get it with `koerper = "..."`, all other players the one from
`[welt] koerper`. Monsters likewise with `koerper = "..."`. In the world editor
it is under 📚 Inhalte → ✋ Körperbau.

```toml
[[koerper]]
id   = "wolf"
name = "Wolf"

[[koerper.teile]]
id      = "maul"
name    = "Maul"
woerter = ["schnauze", "zaehne"]         # further words for looking at it
text    = "Ein langes Maul voller gelblicher Reißzähne."
geruch  = "Der Atem riecht nach rohem Fleisch."
angriff = "beißt"                        # "Ein grauer Wolf beißt dich!"
schaden = 7                              # 0 = normal damage of the monster

[[koerper.teile]]
id      = "pfoten"
name    = "Vorderpfoten"
angriff = "schlägt mit der Pfote nach {ziel_dativ}"   # {ziel} = dich, {ziel_dativ} = dir
schaden = 4
```

Every body part can be described like a detail: `text`, `geruch`,
`geraeusch`, `gefuehl`, `nutzt` and `details` with sub-details. In addition:

| Field | Meaning |
|------|-----------|
| `text_andere` | this is how others see the part ("schau bert hand"), `{name}` = the owner |
| `plaetze` | these equipment slots are carried by the part, e.g. `["kopf", "hals"]` |
| `halten` | a hand: holds weapon, shield or torch |
| `angriff` | attack of monsters (and what others see when a player attacks with it) |
| `angriff_du` | attack of a player without a weapon, e.g. `"schlägst {ziel} mit der Faust"` |
| `schaden` | damage of this attack (0 = normal) |

A body type can also have its **own inventory figure** (`figur` and
`[[koerper.figur_plaetze]]`, as in `[darstellung]`). The dwarves of the sample world
have their own stocky figure this way. With `erbt = "humanoid"`, a
body type takes over all parts of another.

- **Equipment:** If any part specifies `plaetze`, you can only put on things
  for which there is a matching part – a being without a head wears no helmet.
- **Without a weapon**, a player fights with their body parts ("Du schlägst eine
  fette Ratte mit der Faust." (You punch a fat rat.)).
- **Holding:** Parts with `halten = true` are hands. You can only hold as many things
  (slot `waffe`, `schild`, `licht`) as you have hands. So a human with
  two hands holds e.g. sword and shield – there is then
  no hand free for a torch. A two-handed weapon (`haende = 2`) needs both.
- **Attacking:** Monsters attack with the parts that have an `angriff`.
- **Looking:** `schau maul` (at the monster in the room or its corpse),
  `schau hand` (your own body), `schau bert hand` and `schau wolf maul`.
  When you look at a monster or player, it says which body parts you can
  look at more closely.

Without a body type there is no limit on hands, and monsters attack as
before with `angriffe`.

---

## 23. Day and night, seasons and weather

```toml
[zeit]
aktiv               = true
minuten_pro_stunde  = 2.0    # real minutes per game hour: a day lasts 48 minutes
tage_pro_jahreszeit = 7      # a year has 28 game days
morgen = 6                   # the times of day begin at these hours
tag    = 9
abend  = 18
nacht  = 21
text_morgen = "Im Osten färbt sich der Himmel rot – die Sonne geht auf."   # message outdoors
text_nacht  = "Es wird dunkel. Die ersten Sterne erscheinen."
zusatz_nacht = "Es ist Nacht."       # appears outdoors below the room description
text_winter  = "Der Winter hält Einzug."   # message to everyone
wetter_minuten = 15                  # the weather changes roughly this often
```

(There are also `text_tag`, `text_abend`, `zusatz_morgen`, `zusatz_tag`,
`zusatz_abend`, `text_fruehling`, `text_sommer`, `text_herbst`.)

- The game time is calculated from the real clock: it is the same for everyone and
  continues to run when the server is off.
- `zeit` (or `uhr`, `datum`, `wetter`) shows time, day, season and weather.
- Outdoors, the time of day and the weather appear below the room description, e.g.
  "Es ist Nacht. Dichter Nebel liegt über allem." (It is night. Thick fog lies over everything.) When they change, everyone
  outdoors gets a message.
- **Indoors:** Terrain with `drinnen = true` (in `welt.toml`, e.g. house, temple,
  cave) has no weather. A single room can change this with `drinnen = true`
  or `false` (in the world editor: *Drinnen oder draußen*).
- **Different at night:** Rooms can have `beschreibung_nacht` – at night
  this description is then shown (in the world editor below the description: *Bei Nacht*).
- **Your own commands** can be tied to time of day, season and weather
  (example: `sterne` only works at night with a clear sky and only outdoors).
- For scripts: GMCP `Char.Status` contains `time`, `daytime`, `season`, `weather`.

**Weather types** are in `daten/wetter/` (in the world editor: ☁ Wetter):

```toml
[[wetter]]
id      = "schnee"
name    = "Schnee"                         # for "zeit"
text    = "Schneeflocken tanzen durch die Luft."   # outdoors below the room description
beginn  = "Es fängt an zu schneien."       # message when it starts
gewicht = 4                                # how often (higher = more frequent)
jahreszeiten = ["winter"]                  # empty = always
```

---

## 24. Scripts (Lua)

With scripts you build everything that does not exist ready-made: a command that only exists
in one room ("kriech unter den tisch" (crawl under the table)), puzzles, traps, switches,
rewards, events when entering a room and much more. Scripts
are written in **Lua** – a small programming language that is easy to learn
and is used by many other games too.

Scripts are in `daten/skripte/*.lua`. In the world editor there is the
area **📜 Skripte** for this, with a code editor, *Prüfen* (Check; finds typing errors) and a
cheat sheet. Via remote maintenance they are transferred like all other world files;
`neuladen` reloads them.

### An example

```lua
-- "kriech unter den tisch" – only in the tavern
befehl{
  woerter = {"kriech", "krieche", "kriechen"},
  raum    = "taverne",                 -- leave out = everywhere; gebiet = "dorf" works too
  syntax  = "kriech unter den tisch",  -- appears in the help
  hilfe   = "Unter einen der Tische kriechen",
  funktion = function(s, rest, raum)
    if not rest:find("tisch") then
      return false        -- not meant: then the normal commands apply
    end
    s:sende("Du kriechst unter einen der schweren Eichentische.")
    s:andere(s.name .. " kriecht unter einen der Tische.")
    if s.merker.taverne_muenze then
      s:sende("Außer Krümeln ist hier nichts.")
    else
      s:sende("Zwischen den Dielen glänzt eine Silbermünze! Du steckst sie ein.")
      s:geld_aendern(10)
      s:merke("taverne_muenze", true)   -- stays saved: everyone finds it only once
    end
  end,
}
```

- `s` is the player, `rest` is what was typed after the command word
  ("unter den tisch"), `raum` the room.
- Script commands come **before** the built-in commands. So you can also
  change built-in commands in a room. If the function returns `false`,
  the command was not meant and things continue normally.
- More examples are in `daten/skripte/taverne.lua` and `wald.lua`.

### Scripts in rooms, items and NPCs

Instead of in a separate file, a script can also be written directly at a room, an
item or an NPC/monster – in the world editor there is
the field *Skript (Lua)* for this, in the file the field `skript`:

```toml
[[raum]]
id = "keller"
# ...
skript = '''
befehl{
  woerter = {"schieb", "schiebe"},
  funktion = function(s, rest, raum)
    if not rest:find("fass") then return false end
    s:sende("Knirschend rutscht das Fass zur Seite – dahinter ist eine Tür!")
    welt.tuer(raum.id, "west", "offen")
  end,
}
'''
```

- **In a room's script**, commands only apply in this room; events such as
  `bei_betreten(function(s, raum) ... end)` refer to it if no place is given.
- **In an item's script**, commands apply as long as you have it with you
  (or it is in the room); `bei_nehmen(function(s, id, raum) ... end)` etc.
  refer to it.
- **In the script of an NPC/monster**, commands apply as long as it is in the room;
  `bei_gespraech(...)`, `bei_bekommen(...)`, `bei_angriff(...)` refer
  to it.

Three characters `'''` enclose the code; anything may be inside, including
quotation marks and backslashes.

### Registering: commands and events

Every `bei_...` function first takes **where** it applies: a room,
item or monster ID, `"*"` for everywhere – or nothing (then the
owner of the script). If a function returns **`false`**, the normal
action is **prevented** – the function then says itself what happens.

| Call | When (values of the function) |
|--------|---------------------------|
| `befehl{ woerter = {...}, raum = "id", ... }` | A command. Limits: `raum`, `gebiet`, `gegenstand` (you have it with you), `npc` (is in the room) – also as lists |
| `bei_betreten(raum, f)` / `bei_verlassen(raum, f)` | Someone comes / goes `(s, raum)` |
| `bei_gehen(raum, f)` | Someone wants to go through an exit `(s, richtung, raum)` – false = way blocked |
| `bei_tuer(raum, f)` | Someone wants to open, close, unlock or lock a door `(s, aktion, richtung, raum)` |
| `bei_ansehen(raum, f)` | Someone looks at something `(s, was, raum)` – false = you show something yourself |
| `bei_sagen(raum, f)` | Someone says something `(s, text, raum)` |
| `bei_nehmen(gegenstand, f)` | Picking up `(s, id, raum)` |
| `bei_ablegen(gegenstand, f)` | Putting down `(s, id, raum)` |
| `bei_benutzen(gegenstand, f)` | Using, eating, drinking `(s, id, raum)` |
| `bei_anlegen(gegenstand, f)` / `bei_ausziehen(gegenstand, f)` | Putting on / taking off `(s, id, raum)` |
| `bei_gespraech(npc, f)` | Saying, asking or talking to the NPC `(s, text, npc, raum)` – false = you answer yourself |
| `bei_bekommen(npc, f)` | Someone gives the NPC something (`gib brot an wirt`) `(s, id, npc, raum)` – false = it does not take it |
| `bei_angriff(monster, f)` | Someone wants to attack `(s, monster, raum)` – false = prevented |
| `bei_sieg(monster, f)` | Someone has defeated it `(s, monster_id, raum)` |
| `bei_takt(f)` | Every few seconds (tick of the world) |
| `spaeter(sekunden, f)` | Run something later, e.g. close a door again |

**NPCs and monsters** (in `bei_gespraech`, `bei_bekommen`, `bei_angriff` and in
`raum.wesen`) have `npc.name`, `npc.id`, `npc.lp`, `npc.max_lp` and can do:
`npc:sage(text)` (say), `npc:tu(text)` (do: "Der Wirt *nickt*."), `npc:schade(n)` (harm),
`npc:heile(n)` (heal), `npc:gehe(raum)` (go), `npc:verschwinde()` (disappear).

### The player `s`

| Value | Meaning |
|------|-----------|
| `s.name`, `s.raum`, `s.stufe`, `s.rolle` | Name, room ID, level, spieler/baumeister/admin |
| `s.lp`, `s.max_lp`, `s.mp`, `s.max_mp`, `s.ausdauer`, `s.geld` | Values (money in the smallest coin) |
| `s.rasse`, `s.gilde`, `s.berufe` | Race, guild, professions |
| `s.inventar`, `s.angelegt` | List of item IDs; slot → ID |
| `s.fertigkeiten` | Skill → level |
| `s.merker` | What scripts have remembered for them |
| `s.tot`, `s.im_kampf` | true/false (dead, in combat) |

| Action | Effect |
|-----|---------|
| `s:sende(text)` | Text to the player (colours as everywhere: `{gelb}...{/}`) |
| `s:andere(text)` | Text to everyone else in the room |
| `s:hat(id)` | Do they have the item with them or wear it? |
| `s:gib(id, anzahl)` / `s:nimm(id)` | Give / take away an item (`nimm` returns false if they do not have it) |
| `s:geld_aendern(n)` / `s:zahle(n)` | Give or deduct money / pay (false if it is not enough) |
| `s:heile(n)`, `s:schade(n)`, `s:mana(n)`, `s:erfahrung(n)` | Change values (damage can kill) |
| `s:gehe(raum, text_weg, text_an)` | Move to another room |
| `s:merke(name, wert)` | Remember permanently (true/false, number, text; `nil` deletes) |
| `s:befehl("schau")` | Run a normal command for them |
| `s:zauber(id)` | Place the effects of a spell on them (without costs) |
| `s:fortschritt(ziel)` | Quest step `art = "skript"` with this `ziel` counts one further |

### The room and the world

| Value / call | Meaning |
|---------------|-----------|
| `raum.id`, `raum.name`, `raum.gebiet`, `raum.drinnen` | The room |
| `raum.gegenstaende`, `raum.monster`, `raum.spieler` | What is there (IDs or names) |
| `raum.wesen` | NPCs and monsters in the room (with `sage`, `tu` ...) |
| `raum.ausgaenge`, `raum.tueren` | e.g. `raum.ausgaenge.nord` = target, `raum.tueren.nord` = "offen"/"zu"/"verschlossen" (open/closed/locked) |
| `welt.raum(id)`, `welt.spieler(name)`, `welt.gegenstand(id)` | Look up another room, a player (online) or an item |
| `welt.tuer(raum, richtung, "offen"/"zu"/"verschlossen")` | Set a door |
| `welt.ausgang(raum, richtung, ziel)` | Create or redirect an exit; `welt.ausgang_sperren(...)` (block), `welt.ausgang_normal(...)` |
| `welt.raum_zusatz(raum, text)` | Put a line below the room description (`nil` = remove) |
| `welt.sende_raum(raum, text)`, `welt.sende_alle(text)` | Messages |
| `welt.lege(raum, id)`, `welt.entferne(raum, id)` | Put an item into a room / remove it from there |
| `welt.erschaffe(raum, monster)` | Make a monster or an NPC appear |
| `welt.merke(name, wert)`, `welt.merker.name` | Remember for the whole world (stays saved) |
| `welt.zeit.stunde`, `.minute`, `.tageszeit`, `.jahreszeit`, `.wetter` | Day and night (only if switched on) |
| `math.random(1, 6)`, `string.find`, `print(...)` | Lua itself; `print` writes to the server console |

### Good to know

- **Safe:** Scripts have no access to files, programs or the
  network. A script that runs too long (endless loop) is aborted.
- **Errors** are shown by `rmengine --pruefen` (and *Prüfen* in the editor) with file and
  line. Errors during the game are in the server console and are shown to
  builders and admins in the game; players only read "Da ist etwas
  schiefgegangen." (Something went wrong.)
- **Order:** What a script does is carried out by the engine as soon as the script
  has finished. `s.geld` etc. already show the new state within the script.
- **Memories** (`merker`) of the players are in their saved game, those of the world in
  `spieler/welt_merker.json`.
- **Resetting:** Doors, passages opened with scripts and room additions
  are back to their initial state after the world is replenished (every few minutes).
- **Quests:** A step with `art = "skript"` and `ziel = "hebel"` is completed with
  `s:fortschritt("hebel")` – this is how puzzles become quest steps.

---

## 25. Doors

A door is at an exit and automatically also applies to the way back from
the neighbouring room. In the world editor: select a room and tick the
direction under *Türen* (Doors).

```toml
[raum.tueren.runter]
name         = "die Falltür"          # with article (default: "die Tür")
woerter      = ["falltuer", "luke"]   # always also: tuer, tor
beschreibung = "Eine schwere Falltür aus Eichenbohlen."
zu           = true                   # closed at first (default)
verschlossen = false                  # locked at first
schluessel   = "kellerschluessel"     # this item unlocks and locks
versteckt    = false                  # secret door: closed = invisible from here
```

- Players: `oeffne tuer`, `oeffne falltuer`, `oeffne tuer norden`,
  `schliesse tuer`, `aufschliessen tuer` (or `schliesse tuer auf`),
  `abschliessen tuer`, `schau tuer`. Anyone who has the key with them opens a
  locked door straight away.
- The exits show "unten (Falltür zu)" (down (trapdoor closed)). A **secret door** can only be seen
  from the inside; from the outside only when it is open – e.g. via script
  (`welt.tuer("keller", "west", "offen")`, example: the barrel in the wine cellar).
- Monsters do not go through closed doors, and you can only flee through
  open ones.
- When the world is replenished, all doors are back to their initial state.

---

## 26. Large worlds and saving

- **What is saved:** saved games (every few minutes and when stopping),
  items on the ground (`spieler/boden.json`), corpses (`spieler/leichen.json`)
  and memories of the scripts (`spieler/welt_merker.json`). So whatever players put down
  stays there even with `neuladen` and after a restart.
- **Sleeping areas:** Monsters only wander and talk in areas where
  there are players at the moment. The rest of the world costs hardly any computing time.
- **Passwords** are stored with Argon2. Older saved games are
  converted automatically at the next login.
- Measured with 40,000 rooms and 20,000 monsters: loading in 2 seconds, about
  350 MB of memory, less than 2 % computing time when idle; replenishing the
  world takes a few milliseconds.
