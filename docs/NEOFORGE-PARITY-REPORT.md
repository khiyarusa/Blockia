# NeoForge parity report (stage 47)

Reference golden project: `golden/slice-mod` (fixture `slice_project`:
`firecraft:ember_shard` item, `firecraft:ember_block` block + block item,
texture, `ember_block_from_shards` shaped recipe, fa_ir/en_us lang).

| Loader | Version / toolchain | Boot evidence | Result |
|---|---|---|---|
| Fabric | Loader 0.20.1, Fabric API 0.170.1+26.4.1, Loom 1.20.2, Gradle 9.9.4, Java 25 | `boot-logs/stage09-boot.json` in the same CI run | passed |
| NeoForge | 26.4.1.7-beta, ModDevGradle 2.0.152, Gradle 9.9.4, Java 25 | `boot-logs/stage47-neoforge-boot.json` / `.log` | passed |

Registry / data parity assertions (same ids on both loaders):

| Check | Fabric golden | NeoForge golden |
|---|---|---|
| `firecraft:ember_shard` item registered | true | `item:firecraft:ember_shard=true` |
| `firecraft:ember_block` block registered | true | `block:firecraft:ember_block=true` |
| `firecraft:ember_block` block item registered | true | `item:firecraft:ember_block=true` |
| `firecraft:ember_block_from_shards` recipe loaded | true | `recipe:firecraft:ember_block_from_shards=true` |
| `assets/firecraft/lang/fa_ir.json` present | true | `lang:firecraft:fa_ir=true` |
| `assets/firecraft/lang/en_us.json` present | true | `lang:firecraft:en_us=true` |
| Shared `data/` + `assets/` files byte-identical | reference | compared to `golden/slice-mod` in `scripts/neoforge-boot-test.mjs` |

Honest gate:

- NeoForge export is enabled only for the kinds exercised by the parity gate:
  `item`, `block`, `texture`, `recipe`, `lang_entry`.
- Any project containing another node kind (mobs, machines, GUI, professions,
  etc.) is refused for NeoForge in Persian and the matrix/UI keeps those kinds
  labelled «به‌زودی»; Fabric remains the complete shipped target.
- NeoForge 26.4.1.x is pinned as a beta artifact in docs/08; no signed claim
  is made for beta status.
