# Fabric APIs used by firecraft

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `assets/<mod>/sounds.json` + `assets/<mod>/sounds/<id>.ogg` — client sound events, subtitles, default volume/pitch
- `data/<mod>/block_sound_set/<id>.json` — 26.4.1 data-driven block break/place/step/hit/fall sound set
- `data/<mod>/jukebox_song/<id>.json` — 26.4.1 jukebox song metadata (sound_event, length_in_seconds, comparator_output)
- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.sounds.SoundEvent.createVariableRangeEvent` — custom sound events for mob ambient/hurt/death sounds
- `net.minecraft.world.item.Item.Properties.jukeboxPlayable` — music disc item component bound to a data-driven jukebox song
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior

Mixins: none.
