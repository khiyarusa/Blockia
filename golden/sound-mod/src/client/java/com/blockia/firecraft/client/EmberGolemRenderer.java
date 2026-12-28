package com.blockia.firecraft.client;

import net.minecraft.client.renderer.entity.EntityRenderer;
import net.minecraft.client.renderer.entity.EntityRendererProvider;
import net.minecraft.client.renderer.entity.state.EntityRenderState;
import net.minecraft.resources.Identifier;
import com.blockia.firecraft.entity.EmberGolem;

/**
* Renderer for `firecraft:ember_golem` using the project texture `user texture` when provided.
*/
public class EmberGolemRenderer extends EntityRenderer<EmberGolem, EntityRenderState> {
	public static final Identifier TEXTURE = Identifier.fromNamespaceAndPath("firecraft", "textures/entity/ember_golem.png");

	public EmberGolemRenderer(EntityRendererProvider.Context context) {
		super(context);
		this.shadowRadius = 0.5f;
	}

	@Override
	public EntityRenderState createRenderState() {
		return new EntityRenderState();
	}
}
