# Fabric APIs used by firecraft

Every Fabric/Minecraft API used in this generated mod is listed here so a
human can audit dependencies before shipping:

- `assets/<mod>/textures/block/<id>_still.png.mcmeta` — animated still/flow sprite frame timing (frametime)
- `net.fabricmc.api.ClientModInitializer` — client-only entrypoint (client source set)
- `net.fabricmc.api.ModInitializer` — mod entrypoint (common source set)
- `net.fabricmc.fabric.api.client.render.fluid.v1.FluidRenderingRegistry` + `FluidModel.Unbaked` — client still/flow sprites, translucent render layer and animation
- `net.minecraft.core.Registry` + `BuiltInRegistries` — item/block registration
- `net.minecraft.resources.Identifier` — mod namespaced ids
- `net.minecraft.world.item.BucketItem` — bucket item bound to the custom fluid for pickup and placement
- `net.minecraft.world.item.Item`, `Item.Properties`, `BlockItem` — item behavior
- `net.minecraft.world.level.block.Block`, `BlockBehaviour.Properties` — block behavior
- `net.minecraft.world.level.block.LiquidBlock` + `BuiltInRegistries.FLUID` — registered fluid and placeable liquid block
- `net.minecraft.world.level.material.FlowingFluid` / `Fluid.Properties` — custom source+flowing fluid, drag, fog, bucket key

Mixins: none.
