# Blockia loader capability matrix (stage 46)

Pinned reference target: **Fabric**, Minecraft **26.4.1**, Loader **0.20.1**,
Fabric API **0.170.1+26.4.1**, Loom **1.20.2**, Gradle **9.9.4**, Java **25**.
Stage 47 parity gate: NeoForge **26.4.1.7-beta** with ModDevGradle **2.0.152**
is proven for the golden slice project (`item`, `block`, `texture`, `recipe`,
`lang_entry`) via a real headless NeoForge server boot; other kinds remain
labelled «به‌زودی» in the UI until their own parity test exists.

Architecture contract from `crates/blockia-core/src/target.rs`:

- **Shared data** (`data/<mod>/...`): recipes, loot, tags, advancements,
  dimensions/types, biomes, features, structures, enchantments, trades/trade
  sets, blockstates/loot, particle/sound/block-sound-set JSON.
- **Shared assets** (`assets/<mod>/...`): textures, models, language files,
  OGG audio, GUI backgrounds, generated icons.
- **Loader Java/metadata**: registration (`ModBlocks`, `ModItems`, entities,
  menus/screens, block entities, fluids, commands, professions, effects,
  particles, config screen, build metadata). Fabric is the only shipped Java
  target until the stage 47 NeoForge parity gate.

| Node kind | Shared data | Shared assets | Loader Java | Fabric | NeoForge |
|---|---|---|---|---|---|
| item | no | yes | yes | supported | فعال (پاریتی تست‌شده) |
| block | yes | yes | yes | supported | فعال (پاریتی تست‌شده) |
| texture | no | yes | no | supported | فعال (پاریتی تست‌شده) |
| recipe | yes | no | no | supported | فعال (پاریتی تست‌شده) |
| lang_entry | no | yes | no | supported | فعال (پاریتی تست‌شده) |
| food_profile | no | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| tool_profile | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| armor_set | no | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| model | no | yes | no | supported | به‌زودی — منتظر تست پاریتی |
| loot_table | yes | no | no | supported | به‌زودی — منتظر تست پاریتی |
| tag_set | yes | no | no | supported | به‌زودی — منتظر تست پاریتی |
| creative_tab | no | no | yes | supported | به‌زودی — منتظر تست پاریتی |
| mob | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| biome | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| feature | yes | no | yes | supported | به‌زودی — منتظر تست پاریتی |
| structure | yes | no | yes | supported | به‌زودی — منتظر تست پاریتی |
| enchantment | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| effect | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| particle | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| sound | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| gui_screen | no | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| machine | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| redstone | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| profession | yes | no | yes | supported | به‌زودی — منتظر تست پاریتی |
| crop | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| fluid | yes | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| command | no | no | yes | supported | به‌زودی — منتظر تست پاریتی |
| advancement | yes | yes | no | supported | به‌زودی — منتظر تست پاریتی |
| dimension | yes | no | yes | supported | به‌زودی — منتظر تست پاریتی |
| config_key | no | yes | yes | supported | به‌زودی — منتظر تست پاریتی |
| direct_java | no | no | yes | supported | به‌زودی — منتظر تست پاریتی |

Rules:

- The IR never contains loader-specific types.
- NeoForge export is enabled only for the kinds proven by the stage 47 parity
  gate; projects containing other node kinds stay Fabric-only and the UI
  labels each not-yet-supported kind with a Persian reason.
- The Fabric golden project output is asserted byte-identical (slice golden
  test unchanged).
