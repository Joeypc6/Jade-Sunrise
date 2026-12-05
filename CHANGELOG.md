# Changelog

## Unreleased (26.3.17)

Targets Sunrise Dev 814d486. Audit: 91% of Jade 26.3.5 (43 of 47 rows Same, each checked in game; see
PARITY.md).

- Config screens as Jade's: changes are staged until Save & Quit (Cancel puts them and key binds back), Jade's own
  scrolling list with the navigation column and cards, search, Escape one screen back, keys rebound or unbound
  (Escape) in Key Binds, other mods' on/off, cycle, slider and text options, and the `/jadec pin` screen (Ctrl+C
  copies the box).
- Provider API for other mods: priorities (and `sort-order.json`), render, ray-trace and tooltip callbacks, custom
  config types, the harvest tool registry, progress bars. A ray-trace callback now changes the box's icon too.
- Overlay Animation as Jade's: the box fades in and out, stays for the Disappearing Delay (`disappearing_delay` in
  jade.json, in ticks), and slides to a new size over 75 ms.
- Themes: a resource pack's theme colours the title with its own title colour (it stayed white).
- Translations: name classes pick the right form (French feminine titles); right-to-left languages that set `rtl` in
  `jade.metadata` place text as Jade does.
- Debug and info lines at their providers' priorities; campfire cook times drawn over the item.
- A tamed animal's owner line shows only with a known name, as Jade's.
- Show Recipes and Show Uses call the built-in JEI when it is on (Sunrise's native build does not turn the optional
  feature on yet: sunrise-org/sunrise#8081).
- Version 26.3.17, so mods asking for `jade = "^26"` resolve (an `-alpha` version does not match).

Earlier, since 26.3.11:

- Speed and jump factor lines, the `POI:` line and mobs' sitting pose now read the game's own values.
- Icons use the game's pick results (a block's pick-block item, an entity's pick result).
- Options › Mods' Config button opens Jade's config screens.
- Fire ignite and burn odds lines for blocks.
- Mod names come from the installed mods.
- An entity's icon falls back to the game's pick result, and a block's to the player's pick-block stack, without Jade on the server.
- "Edit ignore list in Files…" opens the config folder.
- Updated to Sunrise `main` 1427a62e9c59: collision context and clip outcome for the look-at ray.

- Rebuilt against Sunrise Dev 1: scoped GUI drawing, `/jadec` as a client command with its own executor, config files
  through `config/`, fluid, tag, passenger and effect reads on the current host API.

## 26.3.11 (2026-11-24)

- Fluids: mod fluids and their cauldrons are recognised, fluids are drawn with their own texture and name, and flowing
  water reads as Water.
- Item icons keep their components (glint, dye, heads, pot sherds), and containers group stacks by item and
  components.
- Harvest tools come from the game's own tool rules, so mod tools and blocks are right.
- Enchanting power counts mod blocks that add enchanting power.
- Status effects: hidden effects are left out, levels read as in the game, and the list is ordered and scaled as in
  Jade.
- "Leashed by" shows; the From Eye ray-trace option works; the Player List key is your own binding.
- The config screens' buttons and sliders, mobs' hearts and Jade's own sprites draw again; they showed the
  missing texture or nothing. Button labels are centred.
- Hints show as toasts.
- More entity details as in Jade: the copper golem's antenna, horse markings, fox and armadillo states, and
  whether a wither is powered.
- A command block's command is shortened past 40 characters; the Friction line is gone.
- Each difference from the original is listed in the README, with its Sunrise issue.
