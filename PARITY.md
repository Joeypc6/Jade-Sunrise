# Parity audit: Jade

Audited 2026-12-05. Original: Jade 26.3.5 (Snownee).

**Parity: 38% (18 of 47 rows are Same).**

Same 18, Differs 6, Missing 8, Engine-blocked 4, Untested 11.

Parity is the number of Same rows divided by all rows, rounded to a whole number. A row without test or in-game evidence is Untested and does not count as Same.

"Same" means the code follows the decompiled Jade logic and an in-game test passed on an earlier Sunrise build (the fork build and Dev builds before 814d486). On Dev 814d486 (v26.3.17-alpha.2) only a Linux release build, 15 unit tests and a locked double chest check ran.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Overlay | Block: name, icon, mod name, harvest tool | Same | In-game test (earlier build). |
| Overlay | Breaking progress | Untested | Code present; no in-game check recorded. |
| Overlay | Fluid and cauldron lines | Same | In-game test (earlier build). |
| Overlay | Redstone and crop lines | Same | In-game test (earlier build). |
| Overlay | Furnace lines (input, fuel, arrow, output) | Same | In-game test (earlier build). |
| Overlay | Container contents | Same | In-game test; locked double chests hide contents from either side (checked on Dev 814d486, 15 unit tests). |
| Overlay | Energy lines for machines | Same | Screenshot on the page shows an Iron Furnaces furnace's energy. |
| Overlay | Status effects, mob hearts, entity details (horse markings, fox, armadillo, copper golem, wither) | Untested | Code present; only a cow's health was checked in game. |
| Overlay | Entity overlay on a server that has Jade | Same | In-game test (earlier build). |
| Overlay | Entity overlay on a server without Jade | Engine-blocked | The client cannot read an entity's type, item, pose or synced data: [sunrise-org/sunrise#4741](https://github.com/sunrise-org/sunrise/issues/4741), [sunrise-org/sunrise#5321](https://github.com/sunrise-org/sunrise/issues/5321), [sunrise-org/sunrise#5498](https://github.com/sunrise-org/sunrise/issues/5498). |
| Overlay | Dropped item: the server's pick | Same | In-game test (earlier build). |
| Overlay | Dropped item: its own tooltip lines | Engine-blocked | Waits on [sunrise-org/sunrise#5332](https://github.com/sunrise-org/sunrise/issues/5332). |
| Overlay | Block displays and item displays | Same | In-game test (earlier build). |
| Overlay | Campfire cook time over the item | Differs | Shown as text instead of over the item. |
| Overlay | Fire ignite and burn odds lines | Untested | Code present; no in-game check. |
| Overlay | Narrator: Narrate key | Engine-blocked | Stays silent while the Narrator option is "Chat only": [sunrise-org/sunrise#5496](https://github.com/sunrise-org/sunrise/issues/5496). |
| Options | Lite mode, ignore lists, scale, opacity, fade | Untested | Code present; not checked in game. |
| Options | Overlay position screen (Adjust...) | Same | In-game test (earlier build). |
| Options | Extended reach | Same | In-game test: a chest 9 blocks away, a cow 8 away. |
| Options | Seven themes | Same | In-game test: every theme. |
| Options | Themes from resource packs | Untested | Code present; not tested. |
| Options | Profiles #0 to #3 (presets) | Same | In-game test. |
| Config | Config screens: widgets, search, mod names | Differs | Built from Sunrise's widgets; changes are kept at once, with Done instead of Save & Quit and Cancel. |
| Config | Scrolling list, navigation column and cards in the config screens | Engine-blocked | Waits on a scroll panel with interactive rows: [sunrise-org/sunrise#7273](https://github.com/sunrise-org/sunrise/issues/7273). |
| Config | Escape closes one screen and a key can be unbound | Differs | Escape closes the whole screen and cannot unbind a key. |
| Config | Other mods' options in the config screens | Differs | Shown as on/off toggles only. |
| Config | Open Config Folder; Options > Mods Config button | Untested | Present; not checked. |
| Keys | Open Config, Show Overlay, Toggle Fluid, Show Recipes, Show Uses, Narrate, Show Details, Use Profile #0 to #3 | Untested | Present under Controls; not checked key by key. |
| Commands | /jadec config | Same | In-game test. |
| Commands | /jadec pin (interactive pin screen) | Differs | Pins the overlay in place without Jade's interactive pin screen. |
| Commands | /jadec handlers, use_profile, generate_server_overrides | Untested | Present; not run. |
| Commands | /jade show and hide (operators) | Same | In-game test, including the host's hide reaching a guest. |
| Commands | Game rule jade:max_position_deviation | Same | In-game test. |
| Multiplayer | Server answers only for blocks and entities in reach, with request size and rate caps | Same | Multiplayer attack test (earlier build). |
| Multiplayer | Command blocks' commands and loot tables for operators only; guests' options only narrow | Same | Multiplayer attack test. |
| Provider API | Main provider calls for other mods | Untested | Present in src/api.rs; exercised by a demo mod only on an earlier build. |
| Provider API | Provider priorities | Missing | Not ported. |
| Provider API | Render, ray-trace and tooltip callbacks | Missing | Not ported. |
| Provider API | Custom config types | Missing | Not ported. |
| Provider API | Harvest tool registry | Missing | Not ported. |
| Integration | Recipe lookup through JEI (Show Recipes, Show Uses) | Untested | Present; not run on this build. |
| Integration | REI, Polydex and Tech Reborn energy compatibility | Missing | Not ported. |
| Integration | Debug plugin | Missing | Not ported. |
| Integration | Machine Work progress lines | Missing | Jade does not read the shared Machine Work capability yet. |
| Text | Plural and gender forms in translations | Differs | Always takes "other". |
| Text | Right-to-left layout | Missing | Not supported. |
| Text | Jade's 15 language files | Untested | Included; not checked for missing keys. |
