# Parity audit: Jade

Audited 2026-12-05. Original: Jade 26.3.5 (Snownee).

**Parity: 66% (31 of 47 rows are Same).**

Same 31, Missing 3, Engine-blocked 3, Untested 10.

Parity is the number of Same rows divided by all rows, rounded to a whole number. A row without test or in-game evidence is Untested and does not count as Same.

"Same" means the code follows the decompiled Jade logic and an in-game test passed. Rows tested on Dev 814d486 name their PC test (scripted on the Windows PC, the game offscreen at 1280x720, the scripts in the maintainer's test folder); the other Same rows passed on an earlier Sunrise build (the fork build and Dev builds before 814d486). Builds on the Linux VM and unit tests (27) back the code but never count as in-game evidence.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Overlay | Block: name, icon, mod name, harvest tool | Same | In-game test (earlier build). |
| Overlay | Breaking progress | Same | PC test on Dev 814d486 (t_keys, break_mid.png): the line along the box's bottom fills while an oak log is mined by hand in survival. |
| Overlay | Fluid and cauldron lines | Same | In-game test (earlier build). |
| Overlay | Redstone and crop lines | Same | In-game test (earlier build). |
| Overlay | Furnace lines (input, fuel, arrow, output) | Same | In-game test (earlier build). |
| Overlay | Container contents | Same | In-game test; locked double chests hide contents from either side (checked on Dev 814d486, 15 unit tests). |
| Overlay | Energy lines for machines | Same | Screenshot on the page shows an Iron Furnaces furnace's energy. |
| Overlay | Status effects, mob hearts, entity details (horse markings, fox, armadillo, copper golem, wither) | Same | PC tests on Dev 814d486 (t_b1, t_keys): horse hearts, jump height and speed; cow with Speed II and Regeneration and their times; villager profession and level; fox, copper golem and wolf hearts; armadillo's next scute time. A wolf whose owner has no known name shows no owner line, as Java's AnimalOwnerProvider. The wither was not summoned. |
| Overlay | Entity overlay on a server that has Jade | Same | In-game test (earlier build). |
| Overlay | Entity overlay on a server without Jade | Engine-blocked | The client cannot read an entity's type, item, pose or synced data: [sunrise-org/sunrise#4741](https://github.com/sunrise-org/sunrise/issues/4741), [sunrise-org/sunrise#5321](https://github.com/sunrise-org/sunrise/issues/5321), [sunrise-org/sunrise#5498](https://github.com/sunrise-org/sunrise/issues/5498). |
| Overlay | Dropped item: the server's pick | Same | In-game test (earlier build). |
| Overlay | Dropped item: its own tooltip lines | Engine-blocked | Waits on [sunrise-org/sunrise#5332](https://github.com/sunrise-org/sunrise/issues/5332). |
| Overlay | Block displays and item displays | Same | In-game test (earlier build). |
| Overlay | Campfire cook time over the item | Same | PC test on Dev 814d486 (t_b2, t_cfg): each cooking item with its time left drawn where its count goes (ItemView.amountText), after the block properties at ItemStorageProvider's priority 1000. |
| Overlay | Fire ignite and burn odds lines | Same | PC test on Dev 814d486 (t_b1): oak planks show Ignite odds 5 and Burn odds 20; stone shows neither. |
| Overlay | Narrator: Narrate key | Engine-blocked | Stays silent while the Narrator option is "Chat only": [sunrise-org/sunrise#5496](https://github.com/sunrise-org/sunrise/issues/5496). |
| Options | Lite mode, ignore lists, scale, opacity, fade | Untested | Code present; not checked in game. |
| Options | Overlay position screen (Adjust...) | Same | In-game test (earlier build). |
| Options | Extended reach | Same | In-game test: a chest 9 blocks away, a cow 8 away. |
| Options | Seven themes | Same | In-game test: every theme. |
| Options | Themes from resource packs | Untested | Code present; not tested. |
| Options | Profiles #0 to #3 (presets) | Same | In-game test. |
| Config | Config screens: widgets, search, mod names, Save & Quit and Cancel | Untested | Ported 1:1 (BaseOptionsScreen): changes staged, Save & Quit writes, Cancel reads the file again and puts key binds back; not checked in game. |
| Config | Scrolling list, navigation column and cards in the config screens | Same | PC test on Dev 814d486 (t_cfg2): the options list scrolls, the navigation column jumps to its section, cards carry their icons and the ☰ secondary-options popup opens; Escape goes back one screen and then to the game. |
| Config | Escape closes one screen and a key can be unbound | Untested | Escape goes back one screen (with Cancel's effect) and unbinds a key being set; not checked in game. |
| Config | Other mods' options in the config screens | Untested | On/off, cycle, slider and text options (`register_option_cycle`, `_slider`, `_text`); not checked in game. |
| Config | Open Config Folder; Options > Mods Config button | Untested | Present; not checked. |
| Keys | Open Config, Show Overlay, Toggle Fluid, Show Recipes, Show Uses, Narrate, Show Details, Use Profile #0 to #3 | Untested | Present under Controls; not checked key by key. |
| Commands | /jadec config | Same | In-game test. |
| Commands | /jadec pin (interactive pin screen) | Untested | PinScreen: the box frozen with no background, Escape closes, Ctrl+C copies the box's text (the whole box, not the element under the pointer); not checked in game. |
| Commands | /jadec handlers, use_profile, generate_server_overrides | Same | PC test on Dev 814d486 (t_b1): "Dumped successfully", "Jade profile #1", "Jade profile #0" and "Generated override file: config/jade/server-plugin-overrides.json" in chat. |
| Commands | /jade show and hide (operators) | Same | In-game test, including the host's hide reaching a guest. |
| Commands | Game rule jade:max_position_deviation | Same | In-game test. |
| Multiplayer | Server answers only for blocks and entities in reach, with request size and rate caps | Same | Multiplayer attack test (earlier build). |
| Multiplayer | Command blocks' commands and loot tables for operators only; guests' options only narrow | Same | Multiplayer attack test. |
| Provider API | Main provider calls for other mods | Same | PC tests on Dev 814d486 with a demo mod built against this crate (t_api, t_b3): client lines at HEAD and TAIL, a server provider's lines with its own options, a progress bar (registerProgress), an extra block on the harvest registry. |
| Provider API | Provider priorities | Same | PC test on Dev 814d486 (t_api): the demo's server provider at priority 500 sits between Jade's providers, and `sort-order.json` moves the TAIL and server lines up as in Java. |
| Provider API | Render, ray-trace and tooltip callbacks | Same | PC tests on Dev 814d486 (t_api, t_b3): before-collect drops the box on bedrock, ray-trace shows a diamond block as Block of Gold with its icon, before-render skips obsidian, after-render draws the demo's stripe, and the collected callback sees the lines. |
| Provider API | Custom config types | Untested | Ported (src/api.rs); PC test with a demo mod pending. |
| Provider API | Harvest tool registry | Same | PC test on Dev 814d486 in survival (t_b3): iron shows the stone-tier pickaxe and stone the wooden one, each with the demo's registered stick-tier tool and the red ✗ for a bare hand; hidden in creative by default, as Java's harvest_tool_creative. |
| Integration | Recipe lookup through JEI (Show Recipes, Show Uses) | Untested | Present; not run on this build. |
| Integration | REI, Polydex and Tech Reborn energy compatibility | Missing | Not ported. |
| Integration | Debug plugin | Same | PC test on Dev 814d486 (t_b2): registry name right under the title (-9900), block states (-4500), block properties (0), and the special IDs (BlockEntity, POI) on stairs, a chest, a composter and a campfire. Each provider's lines sit at its Java priority. |
| Integration | Machine Work progress lines | Missing | Jade does not read the shared Machine Work capability yet. |
| Text | Plural and gender forms in translations | Same | ICU `select` picks the case named by the name class from the language's `jade.metadata` (JadeLanguages.getNameClass, java.util.regex via the regex crate). PC test on Dev 814d486 in fr_fr (t_fr): "Trappe en chêne ouverte", "Lanterne engorgée"; unit tests on the shipped fr_fr patterns. |
| Text | Right-to-left layout | Missing | Not supported. |
| Text | Jade's 15 language files | Same | All 15 files have the same keys and values as Jade 26.3.5's (compared key by key); fr_fr loaded in the PC test (t_fr). |
