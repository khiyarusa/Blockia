<script lang="ts">
  import { onMount } from 'svelte';
  import * as THREE from 'three';
  import { app } from '../lib/state.svelte';
  import type { Node, TextureNode } from '../lib/types';
  import Icon from './Icon.svelte';

  interface Props {
    panelOpen?: boolean;
  }
  let { panelOpen = true }: Props = $props();

  let host: HTMLDivElement | undefined = $state();
  let live = $state(false);

  let renderer: THREE.WebGLRenderer | null = null;
  let scene: THREE.Scene | null = null;
  let camera: THREE.PerspectiveCamera | null = null;
  let spin: THREE.Group | null = null;
  let mesh: THREE.Object3D | null = null;
  let armorPieceCount = 0;
  let modelElementCount = 0;
  let pedestalRing: THREE.Mesh | null = null;
  let accentLight: THREE.PointLight | null = null;
  let dust: THREE.Points | null = null;
  let dustBase: Float32Array | null = null;
  let currentMeshKey = '';
  let currentTextureUuid = '';
  let currentDataTexture: THREE.DataTexture | null = null;
  let currentMaterial: THREE.MeshStandardMaterial | null = null;
  let currentExtraMaterials: THREE.MeshStandardMaterial[] = [];
  let particleEmitterNodes: THREE.Mesh[] = [];
  let particleEmitterActive = false;
  let particleEmitterMotion = 0;
  let particleEmitterSpeed = 0.06;
  let particleEmitterFrameCount = 1;
  let particleEmitterFrameTicks = 1;
  let particleEmitterFrame = 0;
  let particleEmitterAge = 0;
  let soundBars: THREE.Mesh[] = [];
  let soundActive = false;
  let soundCategory = 'master';
  let guiActive = false;
  let guiGroup: THREE.Group | null = null;
  let guiContainerSlots = 0;
  let guiPlayerSlots = 0;
  let guiCols = 0;
  let guiRows = 0;
  let machineActive = false;
  let machineGroup: THREE.Group | null = null;
  let machinePreset = 'furnace';
  let machineSlotCount = 0;
  let machineProcesses = 0;
  let redstoneActive = false;
  let redstoneGroup: THREE.Group | null = null;
  let redstonePreset = 'lever';
  let redstonePower = 0;
  let redstoneThreshold = 0;
  let redstoneLit = false;
  let redstoneParts = 0;
  let redstoneLampMat: THREE.MeshStandardMaterial | null = null;
  let redstoneLeverArm: THREE.Mesh | null = null;
  let redstoneWireMeshes: THREE.Mesh[] = [];
  let professionActive = false;
  let professionGroup: THREE.Group | null = null;
  let professionKind = 'villager';
  let professionTrades = 0;
  let professionLevels = 0;
  let professionWorkstation = '';
  let professionParts = 0;
  let professionCoin: THREE.Mesh | null = null;
  let professionEmblemMat: THREE.MeshStandardMaterial | null = null;
  let cropActive = false;
  let cropGroup: THREE.Group | null = null;
  let cropStems: THREE.Mesh[] = [];
  let cropLeaves: THREE.Mesh[] = [];
  let cropFruits: THREE.Mesh[] = [];
  let cropStages = 0;
  let cropMaxAge = 0;
  let cropAge = 0;
  let cropGrowthSpeed = 1;
  let cropLightNeed = 0;
  let cropBonemeal = false;
  let cropDrops = 0;
  let fluidActive = false;
  let fluidGroup: THREE.Group | null = null;
  let fluidWaves: THREE.Mesh[] = [];
  let fluidColor = '#3aa6e0';
  let fluidViscosity = 4;
  let fluidFrames = 8;
  let fluidFrameTicks = 2;
  let fluidBlockForm = true;
  let fluidBucket = '';
  let fluidWaveOffset = 0;
  let commandActive = false;
  let commandGroup: THREE.Group | null = null;
  let commandFloaters: THREE.Mesh[] = [];
  let commandLiteral = '';
  let commandPermission = '';
  let commandBranches = 0;
  let commandArgs = 0;
  let advancementActive = false;
  let advancementGroup: THREE.Group | null = null;
  let advancementId = '';
  let advancementFrame = '';
  let advancementTrigger = '';
  let advancementXp = 0;
  let advancementRecipes = 0;
  let advancementParts = 0;
  let dimensionActive = false;
  let dimensionGroup: THREE.Group | null = null;
  let dimensionId = '';
  let dimensionSky = '';
  let dimensionFog = '';
  let dimensionSkylight = false;
  let dimensionCeiling = false;
  let dimensionFixedTime = false;
  let dimensionScale = 1;
  let dimensionPortal = '';
  let dimensionGenerator = '';
  let dimensionParts = 0;
  let dimensionPortalMat: THREE.MeshStandardMaterial | null = null;
  let dimensionOrb: THREE.Mesh | null = null;
  let configActive = false;
  let configGroup: THREE.Group | null = null;
  let configKey = '';
  let configType = '';
  let configSide = '';
  let configRestart = false;
  let configRange = 0;
  let configParts = 0;
  let javaActive = false;
  let javaGroup: THREE.Group | null = null;
  let javaClass = '';
  let javaPackage = '';
  let javaLines = 0;
  let javaBoundary = false;
  let javaErrors = 0;
  let javaParts = 0;
  let currentArmorTextures: THREE.DataTexture[] = [];
  let entityIdleRoot: THREE.Group | null = null;
  let entityIdleHead: THREE.Group | null = null;
  let entityModelActive = false;
  let entityBoneCount = 0;
  let entityIdleOffset = 0;
  let entityHeadYaw = 0;
  let entityBoneGroups = new Map<string, THREE.Group>();
  let entityBoneBases = new Map<string, THREE.Vector3>();
  let entityAnimations: any[] = [];
  let entityAnimationClip = '';
  let entityAnimationLength = 0;
  let entityAnimationTime = 0;
  let entityAnimationKeyframes = 0;
  let entityAnimatedBones = 0;
  let entityPausedTime = 0;
  let entityLastClipKey = '';
  let raf = 0;
  let resizeObserver: ResizeObserver | null = null;
  let disposed = false;

  // Camera orbit parameters
  const DEFAULT = { az: 0.72, polar: 1.08, dist: 4.25 };
  let az = DEFAULT.az;
  let polar = DEFAULT.polar;
  let dist = DEFAULT.dist;
  let targetAz = az;
  let targetPolar = polar;
  let targetDist = dist;
  const lookTarget = new THREE.Vector3(0, 0.62, 0);
  let flight: {
    fromAz: number;
    toAz: number;
    fromPolar: number;
    toPolar: number;
    fromDist: number;
    toDist: number;
    start: number;
    duration: number;
  } | null = null;

  let dragging = false;
  let lastX = 0;
  let lastY = 0;
  let autoRotate = true;
  let interactionPauseUntil = 0;
  let lastPointerUp = 0;

  // Adaptive quality metrics
  let qualityScale = 1;
  let frameCount = 0;
  let frameAccum = 0;
  let lastFrameTime = 0;
  let lastQualityCheck = 0;
  let fps = 60;
  let lastSwapMs = 0;
  let basePixelRatio = 1;

  const metrics = {
    fps: 60,
    qualityScale: 1,
    lastSwapMs: 0,
    maxFps: 60,
    samples: 0
  };

  function previewTarget(node: Node | null): { node: Node | null; texture: TextureNode | null } {
    if (!node || !app.snapshot) return { node: null, texture: null };
    let target: Node | null = node;
    if (node.kind === 'recipe') {
      target = node.result ? app.snapshot.project.nodes[node.result] ?? null : null;
    } else if (node.kind === 'lang_entry') {
      target = app.sortedNodes().find((n) => n.kind === 'item' || n.kind === 'block') ?? null;
    } else if (node.kind === 'mob' && node.modelRef) {
      const model = app.snapshot.project.nodes[node.modelRef];
      if (model && model.kind === 'model') {
        const texUuid = model.textureRef ?? node.textureRef;
        const t = texUuid ? app.snapshot.project.nodes[texUuid] : null;
        return { node: model, texture: t && t.kind === 'texture' ? t : null };
      }
    }
    if (!target) return { node: null, texture: null };
    if (target.kind === 'texture') return { node: target, texture: target };
    if ((target.kind === 'item' || target.kind === 'block' || target.kind === 'mob') && target.textureRef) {
      const t = app.snapshot.project.nodes[target.textureRef];
      if (t && t.kind === 'texture') return { node: target, texture: t };
    }
    return { node: target, texture: null };
  }

  function fallbackPixels(size = 16): number[] {
    const out: number[] = [];
    for (let y = 0; y < size; y++) {
      for (let x = 0; x < size; x++) {
        const on = ((x >> 2) + (y >> 2)) % 2 === 0;
        if (on) out.push(255, 180, 84, 255);
        else out.push(42, 52, 70, 255);
      }
    }
    return out;
  }

  function makeDataTexture(pixels: number[], size: number): THREE.DataTexture {
    const data = new Uint8Array(size * size * 4);
    if (pixels.length >= data.length) {
      for (let i = 0; i < data.length; i++) data[i] = pixels[i];
    } else {
      const fb = fallbackPixels(size);
      for (let i = 0; i < data.length; i++) data[i] = fb[i] ?? 0;
    }
    const tex = new THREE.DataTexture(data, size, size, THREE.RGBAFormat);
    tex.magFilter = THREE.NearestFilter;
    tex.minFilter = THREE.NearestFilter;
    tex.generateMipmaps = false;
    tex.colorSpace = THREE.SRGBColorSpace;
    tex.needsUpdate = true;
    return tex;
  }

  function applyPixelsToTexture(tex: THREE.DataTexture, pixels: number[], size: number): number {
    const start = performance.now();
    const data = tex.image.data as Uint8Array;
    const expected = size * size * 4;
    if (data && data.length === expected && pixels.length >= expected) {
      for (let i = 0; i < expected; i++) data[i] = pixels[i];
    } else {
      const replacement = makeDataTexture(pixels, size);
      const newData = replacement.image.data as Uint8Array;
      data.set(newData);
      tex.dispose();
      replacement.dispose();
    }
    tex.needsUpdate = true;
    const elapsed = performance.now() - start;
    lastSwapMs = elapsed;
    metrics.lastSwapMs = Number(elapsed.toFixed(3));
    return elapsed;
  }

  function disposeMesh() {
    if (!mesh || !scene) return;
    if (spin) spin.remove(mesh);
    scene.remove(mesh);
    mesh.traverse((obj) => {
      if (obj instanceof THREE.Mesh) {
        obj.geometry.dispose();
        if (Array.isArray(obj.material)) obj.material.forEach((m) => m.dispose());
        else obj.material.dispose();
      }
    });
    for (const t of currentArmorTextures) t.dispose();
    currentArmorTextures = [];
    armorPieceCount = 0;
    modelElementCount = 0;
    entityIdleRoot = null;
    entityIdleHead = null;
    entityModelActive = false;
    entityBoneCount = 0;
    entityIdleOffset = 0;
    entityHeadYaw = 0;
    entityBoneGroups = new Map();
    entityBoneBases = new Map();
    entityAnimations = [];
    entityAnimationClip = '';
    entityAnimationLength = 0;
    entityAnimationTime = 0;
    entityAnimationKeyframes = 0;
    entityAnimatedBones = 0;
    entityPausedTime = 0;
    entityLastClipKey = '';
    mesh = null;
    currentMaterial = null;
    currentExtraMaterials = [];
    particleEmitterNodes = [];
    particleEmitterActive = false;
    particleEmitterFrame = 0;
    particleEmitterAge = 0;
    soundBars = [];
    soundActive = false;
    soundCategory = 'master';
    guiActive = false;
    guiGroup = null;
    guiContainerSlots = 0;
    guiPlayerSlots = 0;
    guiCols = 0;
    guiRows = 0;
    machineActive = false;
    machineGroup = null;
    machinePreset = 'furnace';
    machineSlotCount = 0;
    machineProcesses = 0;
    redstoneActive = false;
    redstoneGroup = null;
    redstonePreset = 'lever';
    redstonePower = 0;
    redstoneThreshold = 0;
    redstoneLit = false;
    redstoneParts = 0;
    redstoneLampMat = null;
    redstoneLeverArm = null;
    redstoneWireMeshes = [];
    professionActive = false;
    professionGroup = null;
    professionKind = 'villager';
    professionTrades = 0;
    professionLevels = 0;
    professionWorkstation = '';
    professionParts = 0;
    professionCoin = null;
    professionEmblemMat = null;
    cropActive = false;
    cropGroup = null;
    cropStems = [];
    cropLeaves = [];
    cropFruits = [];
    cropStages = 0;
    cropMaxAge = 0;
    cropAge = 0;
    cropGrowthSpeed = 1;
    cropLightNeed = 0;
    cropBonemeal = false;
    cropDrops = 0;
    fluidActive = false;
    fluidGroup = null;
    fluidWaves = [];
    fluidColor = '#3aa6e0';
    fluidViscosity = 4;
    fluidFrames = 8;
    fluidFrameTicks = 2;
    fluidBlockForm = true;
    fluidBucket = '';
    fluidWaveOffset = 0;
    commandActive = false;
    commandGroup = null;
    commandFloaters = [];
    commandLiteral = '';
    commandPermission = '';
    commandBranches = 0;
    commandArgs = 0;
    advancementActive = false;
    advancementGroup = null;
    advancementId = '';
    advancementFrame = '';
    advancementTrigger = '';
    advancementXp = 0;
    advancementRecipes = 0;
    advancementParts = 0;
    dimensionActive = false;
    dimensionGroup = null;
    dimensionId = '';
    dimensionSky = '';
    dimensionFog = '';
    dimensionSkylight = false;
    dimensionCeiling = false;
    dimensionFixedTime = false;
    dimensionScale = 1;
    dimensionPortal = '';
    dimensionGenerator = '';
    dimensionParts = 0;
    dimensionPortalMat = null;
    dimensionOrb = null;
    configActive = false;
    configGroup = null;
    configKey = '';
    configType = '';
    configSide = '';
    configRestart = false;
    configRange = 0;
    configParts = 0;
    javaActive = false;
    javaGroup = null;
    javaClass = '';
    javaPackage = '';
    javaLines = 0;
    javaBoundary = false;
    javaErrors = 0;
    javaParts = 0;
  }

  function buildBiomeDiorama(biome: Extract<Node, { kind: 'biome' }>): THREE.Group {
    const group = new THREE.Group();
    const grass = new THREE.MeshStandardMaterial({
      color: new THREE.Color(biome.grassColor),
      roughness: 0.9,
      metalness: 0.04
    });
    const foliage = new THREE.MeshStandardMaterial({
      color: new THREE.Color(biome.foliageColor),
      roughness: 0.85,
      metalness: 0.04
    });
    const water = new THREE.MeshStandardMaterial({
      color: new THREE.Color(biome.waterColor),
      roughness: 0.18,
      metalness: 0.12,
      emissive: new THREE.Color(biome.waterColor),
      emissiveIntensity: 0.12
    });
    const trunk = new THREE.MeshStandardMaterial({ color: 0x5a3b28, roughness: 0.88, metalness: 0.03 });

    const ground = new THREE.Mesh(new THREE.CylinderGeometry(1.34, 1.42, 0.16, 40), grass);
    ground.position.y = 0.25;
    ground.castShadow = true;
    ground.receiveShadow = true;
    group.add(ground);

    const lake = new THREE.Mesh(new THREE.CylinderGeometry(0.56, 0.56, 0.035, 28), water);
    lake.position.set(-0.42, 0.345, 0.34);
    lake.receiveShadow = true;
    group.add(lake);

    const mound = new THREE.Mesh(new THREE.ConeGeometry(0.42, 0.52, 14), grass);
    mound.position.set(0.66, 0.58, -0.38);
    mound.castShadow = true;
    mound.receiveShadow = true;
    group.add(mound);

    const treeAt = (x: number, z: number, scale: number) => {
      const stem = new THREE.Mesh(new THREE.BoxGeometry(0.11, 0.52 * scale, 0.11), trunk);
      stem.position.set(x, 0.33 + 0.26 * scale, z);
      stem.castShadow = true;
      group.add(stem);
      const leaves = new THREE.Mesh(new THREE.BoxGeometry(0.46 * scale, 0.44 * scale, 0.46 * scale), foliage);
      leaves.position.set(x, 0.33 + 0.62 * scale, z);
      leaves.castShadow = true;
      leaves.receiveShadow = true;
      group.add(leaves);
    };
    treeAt(0.55, 0.45, 1.0);
    treeAt(0.18, -0.52, 0.78);
    treeAt(0.98, -0.05, 0.66);

    const fogMat = new THREE.MeshBasicMaterial({
      color: new THREE.Color(biome.fogColor),
      transparent: true,
      opacity: 0.28
    });
    const haze = new THREE.Mesh(new THREE.RingGeometry(1.55, 2.15, 48), fogMat);
    haze.rotation.x = -Math.PI / 2;
    haze.position.y = 0.19;
    group.add(haze);

    return group;
  }

  function buildParticleEmitter(particle: Extract<Node, { kind: 'particle' }>): THREE.Group {
    const group = new THREE.Group();
    const color = /^#[0-9a-fA-F]{6}$/.test(particle.color) ? particle.color : '#ff8a3c';
    const material = new THREE.MeshBasicMaterial({
      color: new THREE.Color(color),
      transparent: true,
      opacity: 0.95,
      side: THREE.DoubleSide
    });
    const nodes: THREE.Mesh[] = [];
    const count = 14;
    for (let i = 0; i < count; i += 1) {
      const m = new THREE.Mesh(new THREE.CircleGeometry(0.085, 10), material.clone());
      m.position.set(0, 0.5, 0);
      group.add(m);
      nodes.push(m);
    }
    particleEmitterNodes = nodes;
    particleEmitterActive = true;
    particleEmitterMotion =
      particle.motion === 'rise' ? 0 : particle.motion === 'fall' ? 1 : particle.motion === 'spiral' ? 2 : 3;
    particleEmitterSpeed = Math.max(0.01, particle.speed);
    particleEmitterFrameCount = Math.max(1, particle.frameCount);
    particleEmitterFrameTicks = Math.max(1, particle.frameTicks);
    particleEmitterFrame = 0;
    particleEmitterAge = 0;
    return group;
  }

  function buildEffectOrb(effect: Extract<Node, { kind: 'effect' }>): THREE.Group {
    const group = new THREE.Group();
    const color = /^#[0-9a-fA-F]{6}$/.test(effect.color) ? effect.color : '#ff8a3c';
    const orb = new THREE.Mesh(
      new THREE.SphereGeometry(0.38, 28, 20),
      new THREE.MeshStandardMaterial({
        color: new THREE.Color(color),
        emissive: new THREE.Color(color),
        emissiveIntensity: 0.55,
        roughness: 0.28,
        metalness: 0.18
      })
    );
    orb.position.y = 0.62;
    orb.castShadow = true;
    orb.receiveShadow = true;
    group.add(orb);
    const halo = new THREE.Mesh(
      new THREE.TorusGeometry(0.56, 0.024, 10, 56),
      new THREE.MeshBasicMaterial({ color: new THREE.Color(color), transparent: true, opacity: 0.7 })
    );
    halo.rotation.x = Math.PI / 2;
    halo.position.y = 0.62;
    group.add(halo);
    const baseRing = new THREE.Mesh(
      new THREE.CylinderGeometry(0.62, 0.72, 0.12, 32),
      new THREE.MeshStandardMaterial({ color: 0x1a2230, roughness: 0.6, metalness: 0.35 })
    );
    baseRing.position.y = 0.22;
    baseRing.receiveShadow = true;
    group.add(baseRing);
    return group;
  }

  function soundAccentColor(category: string): string {
    switch (category) {
      case 'record':
      case 'music':
        return '#ffb454';
      case 'block':
        return '#be966e';
      case 'hostile':
        return '#e66050';
      case 'neutral':
      case 'ambient':
        return '#7ac480';
      case 'weather':
        return '#82b4ff';
      case 'player':
      case 'voice':
        return '#d6a0ff';
      default:
        return '#dcdce4';
    }
  }

  function buildSoundVisual(sound: Extract<Node, { kind: 'sound' }>): THREE.Group {
    const group = new THREE.Group();
    const accent = soundAccentColor(sound.category);
    const disc = new THREE.Mesh(
      new THREE.CylinderGeometry(1.02, 1.02, 0.08, 48),
      new THREE.MeshStandardMaterial({ color: 0x1a202b, roughness: 0.34, metalness: 0.55 })
    );
    disc.rotation.x = Math.PI / 2;
    disc.position.y = 0.72;
    disc.castShadow = true;
    group.add(disc);
    const label = new THREE.Mesh(
      new THREE.CylinderGeometry(0.32, 0.32, 0.095, 36),
      new THREE.MeshStandardMaterial({
        color: new THREE.Color(accent),
        emissive: new THREE.Color(accent),
        emissiveIntensity: 0.35,
        roughness: 0.4,
        metalness: 0.2
      })
    );
    label.rotation.x = Math.PI / 2;
    label.position.y = 0.72;
    group.add(label);
    const halo = new THREE.Mesh(
      new THREE.TorusGeometry(1.18, 0.022, 10, 64),
      new THREE.MeshBasicMaterial({ color: new THREE.Color(accent), transparent: true, opacity: 0.7 })
    );
    halo.rotation.x = Math.PI / 2;
    halo.position.y = 0.72;
    group.add(halo);
    const preview = app.snapshot?.soundPreview?.[sound.uuid];
    const wave = preview?.waveform ?? [];
    const barMat = new THREE.MeshBasicMaterial({
      color: new THREE.Color(accent),
      transparent: true,
      opacity: 0.88
    });
    const bars: THREE.Mesh[] = [];
    const count = 18;
    for (let i = 0; i < count; i += 1) {
      const w = wave.length ? wave[Math.floor((i / count) * wave.length)] : 0.35 + 0.3 * Math.abs(Math.sin(i * 1.3));
      const h = 0.18 + Math.max(0.1, w) * 0.72;
      const bar = new THREE.Mesh(new THREE.BoxGeometry(0.075, h, 0.075), barMat);
      const angle = (i / count) * Math.PI * 2;
      bar.position.set(Math.cos(angle) * 1.46, 0.72, Math.sin(angle) * 1.46);
      bar.userData.baseY = 0.72;
      bar.userData.baseH = h;
      bar.castShadow = true;
      group.add(bar);
      bars.push(bar);
    }
    soundBars = bars;
    soundActive = true;
    soundCategory = sound.category;
    group.scale.setScalar(0.78);
    group.position.y = 0.1;
    const base = new THREE.Mesh(
      new THREE.CylinderGeometry(0.88, 1.04, 0.12, 40),
      new THREE.MeshStandardMaterial({ color: 0x121821, roughness: 0.62, metalness: 0.32 })
    );
    base.position.y = 0.28;
    base.receiveShadow = true;
    group.add(base);
    return group;
  }

  function buildGuiVisual(gui: Extract<Node, { kind: 'gui_screen' }>): THREE.Group {
    const group = new THREE.Group();
    const pv = app.snapshot?.guiPreview?.[gui.uuid];
    const width = pv?.width ?? 176;
    const height = pv?.height ?? 166;
    const scale = Math.min(3.1 / width, 2.25 / height);
    const panelW = width * scale;
    const panelH = height * scale;
    const panel = new THREE.Mesh(
      new THREE.BoxGeometry(panelW, panelH, 0.12),
      new THREE.MeshStandardMaterial({ color: 0x3a281a, roughness: 0.74, metalness: 0.16 })
    );
    panel.castShadow = true;
    panel.receiveShadow = true;
    group.add(panel);
    const frameMat = new THREE.MeshBasicMaterial({ color: 0xffb454, transparent: true, opacity: 0.65 });
    const addFrame = (x: number, y: number, w: number, h: number) => {
      const bar = new THREE.Mesh(new THREE.BoxGeometry(w, h, 0.05), frameMat);
      bar.position.set(x, y, 0.09);
      group.add(bar);
    };
    addFrame(0, panelH / 2 - 0.025, panelW, 0.05);
    addFrame(0, -panelH / 2 + 0.025, panelW, 0.05);
    addFrame(panelW / 2 - 0.025, 0, 0.05, panelH);
    addFrame(-panelW / 2 + 0.025, 0, 0.05, panelH);
    const titleStrip = new THREE.Mesh(
      new THREE.BoxGeometry(panelW * 0.68, 0.075, 0.04),
      new THREE.MeshBasicMaterial({ color: 0xffdcae })
    );
    titleStrip.position.set(-panelW * 0.1, panelH / 2 - 0.12, 0.09);
    group.add(titleStrip);
    const slotMat = new THREE.MeshStandardMaterial({
      color: 0x201712,
      roughness: 0.55,
      metalness: 0.25
    });
    const accentMat = new THREE.MeshStandardMaterial({
      color: 0xffb454,
      emissive: 0xffb454,
      emissiveIntensity: 0.28,
      roughness: 0.4,
      metalness: 0.2
    });
    const playerMat = new THREE.MeshStandardMaterial({
      color: 0x6e8aa8,
      roughness: 0.62,
      metalness: 0.12
    });
    const cell = 16 * scale;
    const placeTile = (x: number, y: number, mat: THREE.Material) => {
      const tile = new THREE.Mesh(new THREE.BoxGeometry(cell * 0.82, cell * 0.82, 0.06), mat);
      tile.position.set((x - width / 2) * scale, (height / 2 - y) * scale, 0.1);
      group.add(tile);
    };
    for (const slot of pv?.slots ?? []) placeTile(slot.x, slot.y, accentMat);
    for (const slot of pv?.playerSlots ?? []) placeTile(slot.x, slot.y, playerMat);
    guiActive = true;
    guiGroup = group;
    guiContainerSlots = pv?.containerSlots ?? gui.slots.length;
    guiPlayerSlots = pv?.playerSlots.length ?? 0;
    guiCols = gui.cols;
    guiRows = gui.rows;
    group.position.y = 0.66;
    group.rotation.x = -0.12;
    group.scale.setScalar(0.62);
    return group;
  }

  function buildMachineVisual(machine: Extract<Node, { kind: 'machine' }>): THREE.Group {
    const group = new THREE.Group();
    const preset = machine.preset;
    const colors: Record<string, number> = {
      furnace: 0x5a5048,
      crusher: 0x4a5562,
      chest: 0x94683a,
      tank: 0x5f8496
    };
    const baseColor = colors[preset] ?? 0x5a5048;
    const base = new THREE.Mesh(
      new THREE.BoxGeometry(0.9, 0.9, 0.9),
      new THREE.MeshStandardMaterial({ color: baseColor, roughness: 0.55, metalness: 0.42 })
    );
    base.position.y = 0.62;
    base.castShadow = true;
    base.receiveShadow = true;
    group.add(base);
    const plate = new THREE.Mesh(
      new THREE.BoxGeometry(0.76, 0.76, 0.06),
      new THREE.MeshStandardMaterial({ color: 0x1c1712, roughness: 0.6, metalness: 0.25 })
    );
    plate.position.set(0, 0.62, 0.47);
    group.add(plate);
    if (preset === 'furnace') {
      const fire = new THREE.Mesh(
        new THREE.BoxGeometry(0.42, 0.24, 0.07),
        new THREE.MeshStandardMaterial({
          color: 0xff8a3c,
          emissive: 0xff7a2a,
          emissiveIntensity: 0.85,
          roughness: 0.3
        })
      );
      fire.position.set(0, 0.5, 0.51);
      group.add(fire);
      const topBar = new THREE.Mesh(
        new THREE.BoxGeometry(0.56, 0.07, 0.07),
        new THREE.MeshStandardMaterial({ color: 0x8b7a68, roughness: 0.5, metalness: 0.5 })
      );
      topBar.position.set(0, 0.82, 0.51);
      group.add(topBar);
    } else if (preset === 'crusher') {
      const ring = new THREE.Mesh(
        new THREE.TorusGeometry(0.22, 0.055, 8, 24),
        new THREE.MeshStandardMaterial({ color: 0xd2dce8, roughness: 0.34, metalness: 0.7 })
      );
      ring.position.set(0, 0.62, 0.53);
      ring.userData.spin = true;
      group.add(ring);
    } else if (preset === 'chest') {
      const band = new THREE.Mesh(
        new THREE.BoxGeometry(0.94, 0.1, 0.94),
        new THREE.MeshStandardMaterial({ color: 0x3b2816, roughness: 0.65, metalness: 0.2 })
      );
      band.position.y = 0.78;
      group.add(band);
      const lock = new THREE.Mesh(
        new THREE.BoxGeometry(0.16, 0.2, 0.08),
        new THREE.MeshStandardMaterial({ color: 0xffcc7a, emissive: 0xffb454, emissiveIntensity: 0.25, roughness: 0.35, metalness: 0.6 })
      );
      lock.position.set(0, 0.74, 0.49);
      group.add(lock);
    } else if (preset === 'tank') {
      const liquid = new THREE.Mesh(
        new THREE.BoxGeometry(0.6, 0.5, 0.1),
        new THREE.MeshStandardMaterial({
          color: 0x6ed0ff,
          emissive: 0x3aa6e0,
          emissiveIntensity: 0.4,
          roughness: 0.15,
          metalness: 0.1,
          transparent: true,
          opacity: 0.85
        })
      );
      liquid.position.set(0, 0.52, 0.47);
      group.add(liquid);
    }
    const top = new THREE.Mesh(
      new THREE.BoxGeometry(0.94, 0.08, 0.94),
      new THREE.MeshStandardMaterial({ color: 0x2a2622, roughness: 0.5, metalness: 0.45 })
    );
    top.position.y = 1.09;
    group.add(top);
    machineActive = true;
    machineGroup = group;
    machinePreset = preset;
    machineSlotCount = machine.slotCount;
    machineProcesses = machine.processes.length;
    group.position.y = 0.05;
    return group;
  }

  function buildProfessionVisual(node: Extract<Node, { kind: 'profession' }>): THREE.Group {
    const group = new THREE.Group();
    const isTrader = node.professionKind === 'wandering_trader';
    const robe = isTrader ? 0x2f5e8c : 0x4a6b3e;
    const robeAccent = isTrader ? 0x7fe6d8 : 0xe8b24a;
    const deck = new THREE.Mesh(
      new THREE.BoxGeometry(1.85, 0.12, 1.15),
      new THREE.MeshStandardMaterial({ color: 0x3a2a1e, roughness: 0.85, metalness: 0.1 })
    );
    deck.position.y = 0.06;
    deck.receiveShadow = true;
    group.add(deck);

    const body = new THREE.Mesh(
      new THREE.CylinderGeometry(0.3, 0.42, 0.78, 10),
      new THREE.MeshStandardMaterial({ color: robe, roughness: 0.7, metalness: 0.08 })
    );
    body.position.set(-0.38, 0.55, 0.08);
    body.castShadow = true;
    group.add(body);

    const head = new THREE.Mesh(
      new THREE.BoxGeometry(0.4, 0.38, 0.4),
      new THREE.MeshStandardMaterial({ color: 0xc9a07a, roughness: 0.75 })
    );
    head.position.set(-0.38, 1.12, 0.08);
    head.castShadow = true;
    group.add(head);

    const hat = new THREE.Mesh(
      new THREE.BoxGeometry(isTrader ? 0.5 : 0.46, 0.14, isTrader ? 0.5 : 0.46),
      new THREE.MeshStandardMaterial({ color: isTrader ? 0x24507a : robeAccent, roughness: 0.6, metalness: 0.12 })
    );
    hat.position.set(-0.38, 1.37, 0.08);
    group.add(hat);

    const nose = new THREE.Mesh(
      new THREE.BoxGeometry(0.12, 0.16, 0.15),
      new THREE.MeshStandardMaterial({ color: 0xb08462, roughness: 0.8 })
    );
    nose.position.set(-0.38, 1.07, 0.31);
    group.add(nose);

    const emblemMat = new THREE.MeshStandardMaterial({
      color: isTrader ? 0x6fe0d2 : 0x7be08e,
      emissive: isTrader ? 0x2aa89a : 0x2c9c48,
      emissiveIntensity: 0.75,
      roughness: 0.25,
      metalness: 0.35
    });
    const coin = new THREE.Mesh(new THREE.CylinderGeometry(0.17, 0.17, 0.06, 18), emblemMat);
    coin.rotation.x = Math.PI / 2;
    coin.position.set(0.34, 1.0, 0.32);
    group.add(coin);
    professionCoin = coin;
    professionEmblemMat = emblemMat;

    const cardCount = Math.min(4, Math.max(1, node.trades.length));
    for (let i = 0; i < cardCount; i += 1) {
      const card = new THREE.Mesh(
        new THREE.BoxGeometry(0.22, 0.3, 0.035),
        new THREE.MeshStandardMaterial({ color: i % 2 === 0 ? 0xf1e3c2 : 0xdac59b, roughness: 0.8 })
      );
      card.position.set(-0.18 + i * 0.24, 0.3 + (i % 2) * 0.04, 0.42);
      card.rotation.z = (i - (cardCount - 1) / 2) * 0.06;
      group.add(card);
    }

    if (!isTrader) {
      const station = new THREE.Mesh(
        new THREE.BoxGeometry(0.62, 0.62, 0.62),
        new THREE.MeshStandardMaterial({ color: 0x8a5a3c, roughness: 0.55, metalness: 0.25 })
      );
      station.position.set(0.54, 0.42, -0.12);
      station.castShadow = true;
      group.add(station);
      const top = new THREE.Mesh(
        new THREE.BoxGeometry(0.66, 0.1, 0.66),
        new THREE.MeshStandardMaterial({ color: robeAccent, roughness: 0.4, metalness: 0.35 })
      );
      top.position.set(0.54, 0.78, -0.12);
      group.add(top);
    } else {
      const sack = new THREE.Mesh(
        new THREE.SphereGeometry(0.28, 12, 10),
        new THREE.MeshStandardMaterial({ color: 0x8a6b46, roughness: 0.9 })
      );
      sack.position.set(0.5, 0.36, -0.08);
      sack.scale.set(1, 0.9, 1);
      group.add(sack);
    }

    const glow = new THREE.PointLight(isTrader ? 0x6fe0d2 : 0xffc66d, 1.0, 3.0);
    glow.position.set(0.34, 1.15, 0.55);
    group.add(glow);

    const levels = new Set(node.trades.filter((t) => t.pool.startsWith('level')).map((t) => t.pool));
    professionActive = true;
    professionGroup = group;
    professionKind = node.professionKind;
    professionTrades = node.trades.length;
    professionLevels = levels.size;
    professionWorkstation = node.workstationBlock.split(':').pop() ?? node.workstationBlock;
    professionParts = group.children.length;
    group.position.y = 0.12;
    return group;
  }

  function buildRedstoneVisual(node: Extract<Node, { kind: 'redstone' }>): THREE.Group {
    const group = new THREE.Group();
    const preset = node.preset;
    const lit = preset === 'lamp'
      ? node.threshold <= 0 || node.power >= node.threshold || node.power > 0
      : node.power > 0;
    const board = new THREE.Mesh(
      new THREE.BoxGeometry(1.75, 0.12, 1.05),
      new THREE.MeshStandardMaterial({ color: 0x2b211a, roughness: 0.8, metalness: 0.15 })
    );
    board.position.y = 0.08;
    board.receiveShadow = true;
    group.add(board);

    const wireMatOn = new THREE.MeshStandardMaterial({
      color: 0xff7a4a,
      emissive: 0xff4a22,
      emissiveIntensity: lit ? 0.9 : 0.12,
      roughness: 0.4
    });
    redstoneWireMeshes = [];
    for (let i = 0; i < 5; i += 1) {
      const seg = new THREE.Mesh(new THREE.BoxGeometry(0.22, 0.05, 0.08), wireMatOn.clone());
      seg.position.set(-0.55 + i * 0.24, 0.16, -0.22);
      if (i < Math.ceil((node.power / 15) * 5)) seg.material = wireMatOn;
      else {
        seg.material = new THREE.MeshStandardMaterial({ color: 0x4a3a32, roughness: 0.7 });
      }
      group.add(seg);
      redstoneWireMeshes.push(seg);
    }

    const baseColor = preset === 'lamp' ? 0x4a3a2e : preset === 'observer' ? 0x3c4048 : 0x6c5b4a;
    const body = new THREE.Mesh(
      new THREE.BoxGeometry(0.58, 0.62, 0.58),
      new THREE.MeshStandardMaterial({ color: baseColor, roughness: 0.55, metalness: 0.35 })
    );
    body.position.set(-0.48, 0.5, 0.12);
    body.castShadow = true;
    group.add(body);

    if (preset === 'lamp' || preset === 'lever' || preset === 'button') {
      const isLamp = preset === 'lamp';
      const lampMat = new THREE.MeshStandardMaterial({
        color: isLamp ? 0xffc866 : preset === 'button' ? 0xc4463c : 0xe4d3a4,
        emissive: isLamp ? 0xff9c2a : 0x000000,
        emissiveIntensity: isLamp ? (lit ? 1.6 : 0.25) : 0.0,
        roughness: 0.35,
        metalness: isLamp ? 0.05 : 0.2
      });
      if (isLamp) redstoneLampMat = lampMat;
      const core = new THREE.Mesh(new THREE.BoxGeometry(0.36, 0.36, 0.6), lampMat);
      core.position.set(0.56, 0.52, 0.12);
      core.castShadow = true;
      group.add(core);
      if (!isLamp) {
        const arm = new THREE.Mesh(
          new THREE.BoxGeometry(0.12, 0.42, 0.12),
          new THREE.MeshStandardMaterial({ color: 0xcbb894, roughness: 0.45, metalness: 0.3 })
        );
        arm.position.set(0.56, 0.72, 0.34);
        arm.rotation.x = lit ? -0.62 : 0.55;
        group.add(arm);
        redstoneLeverArm = arm;
      }
    } else {
      const eye = new THREE.Mesh(
        new THREE.BoxGeometry(0.36, 0.26, 0.06),
        new THREE.MeshStandardMaterial({
          color: 0xb42622,
          emissive: 0x8c1c18,
          emissiveIntensity: lit ? 0.8 : 0.15,
          roughness: 0.35
        })
      );
      eye.position.set(0.56, 0.56, 0.42);
      group.add(eye);
    }
    const glow = new THREE.PointLight(0xff7a3c, lit ? 1.2 : 0.25, 3.2);
    glow.position.set(0.56, 0.85, 0.55);
    group.add(glow);

    redstoneActive = true;
    redstoneGroup = group;
    redstonePreset = preset;
    redstonePower = node.power;
    redstoneThreshold = node.threshold;
    redstoneLit = lit;
    redstoneParts = group.children.length;
    group.position.y = 0.1;
    return group;
  }

  function buildCropVisual(crop: Extract<Node, { kind: 'crop' }>): THREE.Group {
    const group = new THREE.Group();
    const leafColor = /^#[0-9a-fA-F]{6}$/.test(crop.leafColor) ? crop.leafColor : '#4c9a53';
    const fruitColor = /^#[0-9a-fA-F]{6}$/.test(crop.fruitColor) ? crop.fruitColor : '#ff8a3c';
    const soil = new THREE.Mesh(
      new THREE.BoxGeometry(1.5, 0.22, 1.5),
      new THREE.MeshStandardMaterial({ color: 0x4a3423, roughness: 0.95, metalness: 0.02 })
    );
    soil.position.y = 0.06;
    soil.castShadow = true;
    soil.receiveShadow = true;
    group.add(soil);
    const furrow = new THREE.Mesh(
      new THREE.BoxGeometry(1.34, 0.05, 1.34),
      new THREE.MeshStandardMaterial({ color: 0x2f2014, roughness: 0.98, metalness: 0.01 })
    );
    furrow.position.y = 0.18;
    group.add(furrow);
    const leafMat = new THREE.MeshStandardMaterial({
      color: new THREE.Color(leafColor),
      roughness: 0.62,
      metalness: 0.05,
      emissive: new THREE.Color(leafColor),
      emissiveIntensity: 0.12
    });
    const fruitMat = new THREE.MeshStandardMaterial({
      color: new THREE.Color(fruitColor),
      roughness: 0.35,
      metalness: 0.12,
      emissive: new THREE.Color(fruitColor),
      emissiveIntensity: 0.45
    });
    const offsets = [
      { x: 0, z: 0, h: 1.05 },
      { x: -0.34, z: 0.16, h: 0.82 },
      { x: 0.32, z: -0.14, h: 0.88 },
      { x: 0.12, z: 0.36, h: 0.68 },
      { x: -0.22, z: -0.34, h: 0.72 }
    ];
    const stems: THREE.Mesh[] = [];
    const leaves: THREE.Mesh[] = [];
    const fruits: THREE.Mesh[] = [];
    for (let i = 0; i < offsets.length; i += 1) {
      const o = offsets[i];
      const stem = new THREE.Mesh(new THREE.BoxGeometry(0.1, 1, 0.1), leafMat);
      stem.position.set(o.x, 0.2 + o.h * 0.5, o.z);
      stem.userData.baseY = 0.2;
      stem.userData.fullH = o.h;
      stem.castShadow = true;
      group.add(stem);
      stems.push(stem);
      if (i < 4) {
        const leaf = new THREE.Mesh(new THREE.BoxGeometry(0.3, 0.06, 0.16), leafMat);
        leaf.position.set(o.x + (i % 2 === 0 ? 0.17 : -0.17), 0.2 + o.h * 0.55, o.z);
        leaf.rotation.z = i % 2 === 0 ? -0.32 : 0.32;
        leaf.castShadow = true;
        leaf.userData.stem = stem;
        leaf.userData.yFactor = 0.55;
        group.add(leaf);
        leaves.push(leaf);
        const fruit = new THREE.Mesh(new THREE.SphereGeometry(0.105, 14, 12), fruitMat);
        fruit.position.set(o.x * 0.82, 0.2 + o.h * 0.94, o.z * 0.82 + 0.05);
        fruit.castShadow = true;
        group.add(fruit);
        fruits.push(fruit);
      }
    }
    cropActive = true;
    cropGroup = group;
    cropStems = stems;
    cropLeaves = leaves;
    cropFruits = fruits;
    cropStages = crop.stages;
    cropMaxAge = Math.max(0, crop.stages - 1);
    cropAge = 0;
    cropGrowthSpeed = crop.growthSpeed;
    cropLightNeed = crop.lightNeed;
    cropBonemeal = crop.bonemeal;
    cropDrops = crop.drops.length;
    group.position.y = -0.12;
    return group;
  }

  function buildFluidVisual(fluid: Extract<Node, { kind: 'fluid' }>): THREE.Group {
    const group = new THREE.Group();
    const baseColor = /^#[0-9a-fA-F]{6}$/.test(fluid.color) ? fluid.color : '#3aa6e0';
    const base = new THREE.Color(baseColor);
    const stone = new THREE.Mesh(
      new THREE.CylinderGeometry(1.38, 1.48, 0.16, 36),
      new THREE.MeshStandardMaterial({ color: 0x3f4650, roughness: 0.9, metalness: 0.06 })
    );
    stone.position.y = 0.2;
    stone.receiveShadow = true;
    group.add(stone);
    const rim = new THREE.Mesh(
      new THREE.TorusGeometry(1.16, 0.07, 12, 40),
      new THREE.MeshStandardMaterial({ color: 0x8f98a4, roughness: 0.5, metalness: 0.55 })
    );
    rim.rotation.x = Math.PI / 2;
    rim.position.y = 0.34;
    group.add(rim);
    const bodyMat = new THREE.MeshStandardMaterial({
      color: base,
      emissive: base,
      emissiveIntensity: 0.2,
      roughness: 0.16,
      metalness: 0.08,
      transparent: true,
      opacity: 0.82
    });
    const body = new THREE.Mesh(new THREE.CylinderGeometry(1.08, 1.08, 0.56, 36), bodyMat);
    body.position.y = 0.58;
    body.castShadow = true;
    group.add(body);
    const waves: THREE.Mesh[] = [];
    const waveMat = new THREE.MeshStandardMaterial({
      color: new THREE.Color(baseColor).lerp(new THREE.Color(0xffffff), 0.35),
      emissive: base,
      emissiveIntensity: 0.35,
      roughness: 0.12,
      metalness: 0.05,
      transparent: true,
      opacity: 0.72
    });
    for (let i = 0; i < 5; i += 1) {
      const wave = new THREE.Mesh(new THREE.TorusGeometry(0.28 + i * 0.17, 0.025, 8, 28), waveMat);
      wave.rotation.x = Math.PI / 2;
      wave.position.y = 0.89;
      wave.userData.phase = i * 1.1;
      wave.userData.radius = 0.28 + i * 0.17;
      group.add(wave);
      waves.push(wave);
    }
    const bucketMetal = new THREE.MeshStandardMaterial({ color: 0xaab4c0, roughness: 0.42, metalness: 0.62 });
    const bucket = new THREE.Group();
    const pail = new THREE.Mesh(new THREE.CylinderGeometry(0.2, 0.16, 0.28, 18, 1, true), bucketMetal);
    pail.position.y = 0.14;
    bucket.add(pail);
    const pailFluid = new THREE.Mesh(
      new THREE.CylinderGeometry(0.185, 0.185, 0.05, 18),
      new THREE.MeshStandardMaterial({
        color: base,
        emissive: base,
        emissiveIntensity: 0.4,
        roughness: 0.2,
        metalness: 0.05,
        transparent: true,
        opacity: 0.9
      })
    );
    pailFluid.position.y = 0.27;
    bucket.add(pailFluid);
    bucket.position.set(0.92, 0.48, 0.78);
    bucket.rotation.y = -0.4;
    bucket.userData.bob = true;
    group.add(bucket);
    fluidActive = true;
    fluidGroup = group;
    fluidWaves = waves;
    fluidColor = baseColor;
    fluidViscosity = fluid.viscosity;
    fluidFrames = fluid.frames;
    fluidFrameTicks = fluid.frameTicks;
    fluidBlockForm = fluid.blockForm;
    fluidBucket = fluid.bucketItem;
    fluidWaveOffset = 0;
    group.position.y = -0.06;
    return group;
  }

  function buildCommandVisual(command: Extract<Node, { kind: 'command' }>): THREE.Group {
    const group = new THREE.Group();
    const base = new THREE.Mesh(
      new THREE.CylinderGeometry(1.36, 1.46, 0.16, 36),
      new THREE.MeshStandardMaterial({ color: 0x2c2938, roughness: 0.86, metalness: 0.12 })
    );
    base.position.y = 0.22;
    base.receiveShadow = true;
    group.add(base);
    const consoleBody = new THREE.Mesh(
      new THREE.BoxGeometry(1.55, 0.92, 0.86),
      new THREE.MeshStandardMaterial({ color: 0x322b46, roughness: 0.5, metalness: 0.35 })
    );
    consoleBody.position.y = 0.78;
    consoleBody.castShadow = true;
    group.add(consoleBody);
    const screen = new THREE.Mesh(
      new THREE.PlaneGeometry(1.28, 0.64),
      new THREE.MeshStandardMaterial({
        color: 0x120d22,
        emissive: 0x9c7bff,
        emissiveIntensity: 0.55,
        roughness: 0.22,
        metalness: 0.05
      })
    );
    screen.position.set(0, 0.8, 0.44);
    group.add(screen);
    const promptMat = new THREE.MeshStandardMaterial({
      color: 0xcdb7f5,
      emissive: 0x9c7bff,
      emissiveIntensity: 0.75,
      roughness: 0.3,
      metalness: 0.1
    });
    const barCount = Math.min(5, Math.max(1, command.branches.length));
    for (let i = 0; i < barCount; i += 1) {
      const width = 0.36 + ((i * 37) % 60) / 100;
      const bar = new THREE.Mesh(new THREE.BoxGeometry(width, 0.055, 0.03), promptMat);
      bar.position.set(-0.42 + width * 0.5, 1.02 - i * 0.105, 0.46);
      group.add(bar);
    }
    const floaters: THREE.Mesh[] = [];
    const argCount = Math.min(6, Math.max(1, command.branches.reduce((sum: number, b: { arguments: unknown[] }) => sum + b.arguments.length, 0)));
    const argMat = new THREE.MeshStandardMaterial({
      color: 0xffd38a,
      emissive: 0xffb454,
      emissiveIntensity: 0.55,
      roughness: 0.35,
      metalness: 0.2
    });
    for (let i = 0; i < argCount; i += 1) {
      const cube = new THREE.Mesh(new THREE.BoxGeometry(0.14, 0.14, 0.14), argMat);
      const angle = (i / argCount) * Math.PI * 2;
      cube.position.set(Math.cos(angle) * 0.82, 1.5 + Math.sin(i * 1.3) * 0.08, Math.sin(angle) * 0.52);
      cube.userData.phase = i * 1.37;
      group.add(cube);
      floaters.push(cube);
    }
    commandActive = true;
    commandGroup = group;
    commandFloaters = floaters;
    commandLiteral = command.literal;
    commandPermission = command.permission;
    commandBranches = command.branches.length;
    commandArgs = command.branches.reduce((sum: number, b: { arguments: unknown[] }) => sum + b.arguments.length, 0);
    group.position.y = -0.04;
    return group;
  }

  function buildAdvancementVisual(adv: Extract<Node, { kind: 'advancement' }>): THREE.Group {
    const group = new THREE.Group();
    const base = new THREE.Mesh(
      new THREE.CylinderGeometry(1.3, 1.42, 0.18, 36),
      new THREE.MeshStandardMaterial({ color: 0x2c2933, roughness: 0.84, metalness: 0.15 })
    );
    base.position.y = 0.2;
    base.receiveShadow = true;
    group.add(base);
    const frameColor =
      adv.frame === 'challenge' ? 0xff6b6b : adv.frame === 'goal' ? 0xffc857 : 0x9c7bff;
    const cupMat = new THREE.MeshStandardMaterial({
      color: frameColor,
      emissive: frameColor,
      emissiveIntensity: adv.frame === 'task' ? 0.25 : 0.5,
      roughness: 0.32,
      metalness: 0.55
    });
    const body = new THREE.Mesh(new THREE.CylinderGeometry(0.55, 0.42, 0.7, 24, 1, true), cupMat);
    body.position.y = 1.12;
    body.castShadow = true;
    group.add(body);
    const bowl = new THREE.Mesh(new THREE.SphereGeometry(0.42, 24, 16), cupMat);
    bowl.scale.y = 0.55;
    bowl.position.y = 0.86;
    group.add(bowl);
    const stem = new THREE.Mesh(new THREE.CylinderGeometry(0.11, 0.16, 0.42, 16), cupMat);
    stem.position.y = 0.55;
    group.add(stem);
    const plaque = new THREE.Mesh(
      new THREE.BoxGeometry(0.95, 0.26, 0.2),
      new THREE.MeshStandardMaterial({ color: 0x2d243a, roughness: 0.6, metalness: 0.3 })
    );
    plaque.position.y = 0.31;
    group.add(plaque);
    for (const side of [-1, 1]) {
      const handle = new THREE.Mesh(new THREE.TorusGeometry(0.2, 0.045, 10, 22), cupMat);
      handle.position.set(side * 0.55, 1.15, 0);
      handle.rotation.y = Math.PI / 2;
      group.add(handle);
    }
    const star = new THREE.Mesh(
      new THREE.OctahedronGeometry(0.18, 0),
      new THREE.MeshStandardMaterial({
        color: 0xfff1b8,
        emissive: 0xffd166,
        emissiveIntensity: 0.7,
        roughness: 0.25,
        metalness: 0.4
      })
    );
    star.position.y = 1.72;
    star.rotation.z = Math.PI / 4;
    group.add(star);
    const recipeCount = Math.min(6, adv.rewardRecipes.length);
    const ribbonMat = new THREE.MeshStandardMaterial({
      color: 0x6ee7ff,
      emissive: 0x3aa6e0,
      emissiveIntensity: 0.35,
      roughness: 0.4,
      metalness: 0.2
    });
    for (let i = 0; i < recipeCount; i += 1) {
      const ribbon = new THREE.Mesh(new THREE.BoxGeometry(0.12, 0.4, 0.05), ribbonMat);
      const angle = (i / Math.max(1, recipeCount)) * Math.PI * 2;
      ribbon.position.set(Math.cos(angle) * 0.7, 1.45 + (i % 2) * 0.12, Math.sin(angle) * 0.7);
      ribbon.rotation.y = -angle;
      group.add(ribbon);
    }
    advancementActive = true;
    advancementGroup = group;
    advancementId = adv.id;
    advancementFrame = adv.frame;
    advancementTrigger = adv.triggerKind;
    advancementXp = adv.rewardXp;
    advancementRecipes = adv.rewardRecipes.length;
    advancementParts = group.children.length;
    group.scale.setScalar(0.74);
    group.position.y = -0.04;
    return group;
  }

  function buildDimensionVisual(dim: Extract<Node, { kind: 'dimension' }>): THREE.Group {
    const group = new THREE.Group();
    const base = new THREE.Mesh(
      new THREE.CylinderGeometry(1.42, 1.54, 0.18, 40),
      new THREE.MeshStandardMaterial({ color: 0x27232f, roughness: 0.85, metalness: 0.12 })
    );
    base.position.y = 0.16;
    base.receiveShadow = true;
    group.add(base);
    const groundColor = dim.generator === 'flat' ? 0x5c7a55 : 0x6b6f7a;
    const ground = new THREE.Mesh(
      new THREE.CylinderGeometry(1.25, 1.33, 0.14, 36),
      new THREE.MeshStandardMaterial({ color: groundColor, roughness: 0.9, metalness: 0.04 })
    );
    ground.position.y = 0.32;
    group.add(ground);
    const portalColor = /^#[0-9a-fA-F]{6}$/.test(dim.skyColor) ? dim.skyColor : '#78a7ff';
    const frameMat = new THREE.MeshStandardMaterial({
      color: 0x2f2a3c,
      roughness: 0.42,
      metalness: 0.35
    });
    const portalMat = new THREE.MeshStandardMaterial({
      color: portalColor,
      emissive: portalColor,
      emissiveIntensity: 0.65,
      roughness: 0.2,
      metalness: 0.1,
      transparent: true,
      opacity: 0.82
    });
    const portalGroup = new THREE.Group();
    for (const side of [-1, 1]) {
      const pillar = new THREE.Mesh(new THREE.BoxGeometry(0.18, 1.25, 0.24), frameMat);
      pillar.position.set(side * 0.48, 1.04, 0);
      pillar.castShadow = true;
      portalGroup.add(pillar);
    }
    const lintel = new THREE.Mesh(new THREE.BoxGeometry(1.14, 0.18, 0.24), frameMat);
    lintel.position.set(0, 1.72, 0);
    portalGroup.add(lintel);
    const portalPlane = new THREE.Mesh(new THREE.PlaneGeometry(0.78, 1.12), portalMat);
    portalPlane.position.set(0, 1.02, 0.01);
    portalGroup.add(portalPlane);
    if (!dim.portalBlock.trim()) {
      portalGroup.visible = false;
    }
    portalGroup.position.set(0.05, 0, 0.05);
    portalGroup.rotation.y = 0.35;
    group.add(portalGroup);
    if (dim.hasCeiling) {
      const ceiling = new THREE.Mesh(
        new THREE.BoxGeometry(1.7, 0.14, 1.7),
        new THREE.MeshStandardMaterial({ color: 0x35313f, roughness: 0.85, metalness: 0.1 })
      );
      ceiling.position.set(-0.15, 1.95, -0.2);
      group.add(ceiling);
    }
    if (dim.hasSkylight) {
      const cloudMat = new THREE.MeshStandardMaterial({
        color: 0xf2f5ff,
        emissive: 0xbfd4ff,
        emissiveIntensity: 0.18,
        roughness: 0.9,
        transparent: true,
        opacity: 0.72
      });
      for (let i = 0; i < 4; i += 1) {
        const cloud = new THREE.Mesh(new THREE.SphereGeometry(0.16, 12, 8), cloudMat);
        cloud.scale.set(1.8, 0.55, 1.1);
        cloud.position.set(-0.9 + i * 0.62, 1.82 + (i % 2) * 0.18, -0.72 + (i % 3) * 0.24);
        group.add(cloud);
      }
    }
    const orbColor = dim.hasFixedTime ? (dim.hasSkylight ? 0xfff1b8 : 0xd57bff) : 0xffd166;
    const orbMat = new THREE.MeshStandardMaterial({
      color: orbColor,
      emissive: orbColor,
      emissiveIntensity: 0.55,
      roughness: 0.3,
      metalness: 0.25
    });
    const orb = new THREE.Mesh(new THREE.SphereGeometry(0.24, 20, 14), orbMat);
    orb.position.set(-0.92, 1.56, 0.45);
    group.add(orb);
    for (let i = 0; i < 3; i += 1) {
      const crystal = new THREE.Mesh(new THREE.ConeGeometry(0.12, 0.34, 5), frameMat);
      const angle = (i / 3) * Math.PI * 2 + 0.5;
      crystal.position.set(Math.cos(angle) * 0.78, 0.55, Math.sin(angle) * 0.78);
      group.add(crystal);
    }
    dimensionActive = true;
    dimensionGroup = group;
    dimensionId = dim.id;
    dimensionSky = dim.skyColor;
    dimensionFog = dim.fogColor;
    dimensionSkylight = dim.hasSkylight;
    dimensionCeiling = dim.hasCeiling;
    dimensionFixedTime = dim.hasFixedTime;
    dimensionScale = dim.coordinateScale;
    dimensionPortal = dim.portalBlock;
    dimensionGenerator = dim.generator;
    dimensionParts = group.children.length;
    dimensionPortalMat = portalMat;
    dimensionOrb = orb;
    group.position.y = -0.04;
    return group;
  }

  function buildConfigVisual(cfg: Extract<Node, { kind: 'config_key' }>): THREE.Group {
    const group = new THREE.Group();
    const base = new THREE.Mesh(
      new THREE.CylinderGeometry(1.3, 1.42, 0.18, 36),
      new THREE.MeshStandardMaterial({ color: 0x252b2a, roughness: 0.85, metalness: 0.15 })
    );
    base.position.y = 0.18;
    base.receiveShadow = true;
    group.add(base);
    const panel = new THREE.Mesh(
      new THREE.BoxGeometry(1.5, 0.95, 0.24),
      new THREE.MeshStandardMaterial({ color: 0x2a3331, roughness: 0.5, metalness: 0.35 })
    );
    panel.position.y = 0.95;
    panel.rotation.y = 0.22;
    panel.castShadow = true;
    group.add(panel);
    const screen = new THREE.Mesh(
      new THREE.PlaneGeometry(1.22, 0.66),
      new THREE.MeshStandardMaterial({
        color: 0x0c1915,
        emissive: 0x3ad6a0,
        emissiveIntensity: 0.4,
        roughness: 0.25,
        metalness: 0.05
      })
    );
    screen.position.set(0.06, 0.96, 0.14);
    screen.rotation.y = 0.22;
    group.add(screen);
    const sliderCount = 3;
    const sliderMat = new THREE.MeshStandardMaterial({
      color: 0x9ff5d4,
      emissive: 0x4dffbf,
      emissiveIntensity: 0.55,
      roughness: 0.35,
      metalness: 0.15
    });
    for (let i = 0; i < sliderCount; i += 1) {
      const track = new THREE.Mesh(new THREE.BoxGeometry(0.8, 0.035, 0.04), sliderMat);
      const x = -0.24 + 0.22 * ((i * 53) % 3);
      track.position.set(x, 1.12 - i * 0.17, 0.27);
      track.rotation.y = 0.22;
      group.add(track);
      const knob = new THREE.Mesh(new THREE.BoxGeometry(0.12, 0.12, 0.07), sliderMat);
      knob.position.set(-0.55 + 0.35 * i, 1.12 - i * 0.17, 0.28);
      knob.rotation.y = 0.22;
      group.add(knob);
    }
    const gearMat = new THREE.MeshStandardMaterial({
      color: 0xffd166,
      emissive: 0xffb84d,
      emissiveIntensity: 0.4,
      roughness: 0.35,
      metalness: 0.55
    });
    for (const side of [-1, 1]) {
      const post = new THREE.Mesh(new THREE.BoxGeometry(0.13, 0.7, 0.13), gearMat);
      post.position.set(side * 0.78, 0.72, -0.1);
      group.add(post);
    }
    if (cfg.requiresRestart) {
      const warnMat = new THREE.MeshStandardMaterial({
        color: 0xff6b6b,
        emissive: 0xff6b6b,
        emissiveIntensity: 0.5,
        roughness: 0.35,
        metalness: 0.2
      });
      const beacon = new THREE.Mesh(new THREE.ConeGeometry(0.14, 0.36, 6), warnMat);
      beacon.position.set(0.88, 1.62, -0.1);
      group.add(beacon);
    }
    configActive = true;
    configGroup = group;
    configKey = cfg.key;
    configType = cfg.valueType;
    configSide = cfg.side;
    configRestart = cfg.requiresRestart;
    configRange = Number(cfg.maxValue) - Number(cfg.minValue);
    configParts = group.children.length;
    group.position.y = -0.04;
    return group;
  }

  function buildJavaVisual(file: Extract<Node, { kind: 'direct_java' }>): THREE.Group {
    const group = new THREE.Group();
    const base = new THREE.Mesh(
      new THREE.CylinderGeometry(1.3, 1.42, 0.18, 36),
      new THREE.MeshStandardMaterial({ color: 0x2b2633, roughness: 0.85, metalness: 0.15 })
    );
    base.position.y = 0.18;
    base.receiveShadow = true;
    group.add(base);
    const page = new THREE.Mesh(
      new THREE.BoxGeometry(1.25, 1.42, 0.18),
      new THREE.MeshStandardMaterial({ color: 0xf0ebe0, roughness: 0.7, metalness: 0.05 })
    );
    page.position.set(0, 1.02, 0);
    page.rotation.y = 0.25;
    page.castShadow = true;
    group.add(page);
    const codeMat = new THREE.MeshStandardMaterial({
      color: 0x4b3f63,
      emissive: 0x9c7bff,
      emissiveIntensity: 0.28,
      roughness: 0.45,
      metalness: 0.1
    });
    const lineCount = Math.min(7, Math.max(3, Math.min(9, file.source.split('\n').length)));
    for (let i = 0; i < lineCount; i += 1) {
      const width = 0.48 + ((i * 37) % 45) / 100;
      const line = new THREE.Mesh(new THREE.BoxGeometry(width, 0.055, 0.03), codeMat);
      line.position.set(-0.36 + width * 0.5, 1.55 - i * 0.13, 0.11);
      line.rotation.y = 0.25;
      group.add(line);
    }
    const bracketMat = new THREE.MeshStandardMaterial({
      color: 0xffb454,
      emissive: 0xffb454,
      emissiveIntensity: 0.42,
      roughness: 0.35,
      metalness: 0.4
    });
    for (const side of [-1, 1]) {
      const bracket = new THREE.Mesh(new THREE.BoxGeometry(0.16, 0.2, 0.16), bracketMat);
      bracket.position.set(side * 0.78, 1.82, -0.12);
      group.add(bracket);
    }
    const marker = new THREE.Mesh(
      new THREE.BoxGeometry(0.92, 0.08, 0.08),
      new THREE.MeshStandardMaterial({
        color: file.boundaryMarker ? 0x4dffbf : 0xff6b6b,
        emissive: file.boundaryMarker ? 0x4dffbf : 0xff6b6b,
        emissiveIntensity: 0.55,
        roughness: 0.3,
        metalness: 0.2
      })
    );
    marker.position.set(0, 0.46, 0.34);
    marker.rotation.y = 0.25;
    group.add(marker);
    javaActive = true;
    javaGroup = group;
    javaClass = file.className;
    javaPackage = file.packageName;
    javaLines = file.source.split('\n').length;
    javaBoundary = Boolean(file.boundaryMarker);
    javaErrors = 0;
    javaParts = group.children.length;
    group.position.y = -0.04;
    return group;
  }

  function buildStructureTemplate(structure: Extract<Node, { kind: 'structure' }>): THREE.Group {
    const group = new THREE.Group();
    if (structure.blocks.length === 0) return group;
    const sx = Math.max(...structure.blocks.map((b) => b.x)) + 1;
    const sy = Math.max(...structure.blocks.map((b) => b.y)) + 1;
    const sz = Math.max(...structure.blocks.map((b) => b.z)) + 1;
    const unit = Math.min(1.7 / sx, 1.15 / sy, 1.7 / sz);
    const box = unit * 0.86;
    const mats = new Map<string, THREE.MeshStandardMaterial>();
    const matFor = (id: string): THREE.MeshStandardMaterial => {
      const cached = mats.get(id);
      if (cached) return cached;
      let color = new THREE.Color(0x8a8f99);
      if (id === 'minecraft:chest') color = new THREE.Color(0xb87a32);
      else {
        let h = 0;
        for (const ch of id) h = (h * 31 + ch.charCodeAt(0)) >>> 0;
        color = new THREE.Color().setHSL(((h % 360) / 360) * 0.8 + 0.03, 0.45, 0.5);
      }
      let map: THREE.DataTexture | null = null;
      const block = app.sortedNodes().find((n) => n.kind === 'block' && n.id === id);
      if (block && block.kind === 'block' && block.textureRef) {
        const texNode = app.snapshot?.project.nodes[block.textureRef];
        if (texNode && texNode.kind === 'texture') {
          map = makeDataTexture(texNode.pixels, texNode.size);
          currentArmorTextures.push(map);
        }
      }
      const mat = new THREE.MeshStandardMaterial({
        color: map ? new THREE.Color(0xffffff) : color,
        map,
        roughness: 0.72,
        metalness: 0.08
      });
      mats.set(id, mat);
      return mat;
    };
    for (const block of structure.blocks) {
      const meshBlock = new THREE.Mesh(new THREE.BoxGeometry(box, box, box), matFor(block.block));
      meshBlock.position.set(
        (block.x + 0.5 - sx / 2) * unit,
        0.18 + (block.y + 0.5) * unit,
        (block.z + 0.5 - sz / 2) * unit
      );
      meshBlock.castShadow = true;
      meshBlock.receiveShadow = true;
      group.add(meshBlock);
    }
    return group;
  }

  function buildArmorStand(armor: Extract<Node, { kind: 'armor_set' }>): THREE.Group {
    const group = new THREE.Group();
    const wood = new THREE.MeshStandardMaterial({ color: 0x5a4433, roughness: 0.78, metalness: 0.05 });
    const woodDark = new THREE.MeshStandardMaterial({ color: 0x2b211a, roughness: 0.85, metalness: 0.04 });
    const addBox = (
      mat: THREE.Material,
      sx: number,
      sy: number,
      sz: number,
      x: number,
      y: number,
      z: number,
      armorPiece = false
    ) => {
      const m = new THREE.Mesh(new THREE.BoxGeometry(sx, sy, sz), mat);
      m.position.set(x, y, z);
      m.castShadow = true;
      m.receiveShadow = true;
      group.add(m);
      if (armorPiece) armorPieceCount += 1;
      return m;
    };
    const pieceMat = (index: number, fallback: number) => {
      const uuid = armor.textures[index];
      if (uuid && app.snapshot) {
        const node = app.snapshot.project.nodes[uuid];
        if (node && node.kind === 'texture') {
          const tex = makeDataTexture(node.pixels, node.size);
          currentArmorTextures.push(tex);
          return new THREE.MeshStandardMaterial({
            map: tex,
            roughness: 0.44,
            metalness: 0.38,
            emissive: new THREE.Color(0x3a1d08),
            emissiveIntensity: 0.16
          });
        }
      }
      return new THREE.MeshStandardMaterial({
        color: fallback,
        roughness: 0.5,
        metalness: 0.3
      });
    };
    // Wooden armor stand frame (original procedural model).
    addBox(woodDark, 0.92, 0.08, 0.58, 0, -0.58, 0);
    addBox(wood, 0.14, 0.12, 0.14, 0, -0.5, 0);
    addBox(wood, 0.11, 0.86, 0.11, 0, -0.08, 0);
    addBox(wood, 1.04, 0.1, 0.1, 0, 0.3, 0);
    addBox(wood, 0.16, 0.07, 0.16, 0, 0.94, 0);
    // Four armor pieces, each with its own selected texture.
    const helmetMat = pieceMat(0, 0xffb454);
    addBox(helmetMat, 0.52, 0.46, 0.52, 0, 0.68, 0, true);
    addBox(woodDark, 0.42, 0.16, 0.035, 0, 0.66, 0.27);
    const chestMat = pieceMat(1, 0xd88a3a);
    addBox(chestMat, 0.66, 0.48, 0.38, 0, 0.26, 0, true);
    addBox(chestMat, 0.25, 0.3, 0.3, 0.47, 0.26, 0, true);
    addBox(chestMat, 0.25, 0.3, 0.3, -0.47, 0.26, 0, true);
    const legsMat = pieceMat(2, 0xb87032);
    addBox(legsMat, 0.29, 0.34, 0.31, 0.17, -0.12, 0, true);
    addBox(legsMat, 0.29, 0.34, 0.31, -0.17, -0.12, 0, true);
    const bootsMat = pieceMat(3, 0x9c5a28);
    addBox(bootsMat, 0.31, 0.2, 0.36, 0.17, -0.39, 0.02, true);
    addBox(bootsMat, 0.31, 0.2, 0.36, -0.17, -0.39, 0.02, true);
    return group;
  }

  function applyItemPose(target: THREE.Object3D) {
    if (app.itemViewMode === 'handheld') {
      target.rotation.set(0.2, 0.45, -0.58);
      target.position.set(0.14, 0.02, 0.16);
    } else {
      target.rotation.set(-0.08, 0, -0.14);
      target.position.set(0, 0, 0);
    }
  }

  function rebuildObject() {
    if (!scene || !spin) return;
    const { node, texture } = previewTarget(app.selectedNode());
    const texKey = texture ? `${texture.uuid}:${texture.size}` : 'none';
    const extra =
      node?.kind === 'block'
        ? `${node.light}:${node.hardness}`
        : node?.kind === 'item'
          ? `${node.glint}:${node.fireResistant}:${node.rarity}`
          : node?.kind === 'armor_set'
            ? `${node.defense.join(',')}:${node.textures.join(',')}:${node.toughness}:${node.knockbackResistance}:${node.equipSound}`
            : node?.kind === 'model'
              ? `${node.parent}:${node.textureRef}:${JSON.stringify(node.elements)}:${JSON.stringify(node.display)}:${node.entity ?? false}:${JSON.stringify(node.bones ?? [])}:${JSON.stringify(node.resolution ?? null)}:${JSON.stringify(node.animations ?? [])}`
              : node?.kind === 'mob'
                ? `${node.width}:${node.height}:${node.behavior}:${node.textureRef}`
                : node?.kind === 'biome'
                  ? `${node.skyColor}:${node.fogColor}:${node.waterColor}:${node.grassColor}:${node.foliageColor}:${node.dimension}`
                  : node?.kind === 'structure'
                    ? `${JSON.stringify(node.blocks)}:${node.dimension}`
                    : node?.kind === 'effect'
                      ? `${node.color}:${node.category}:${node.tickAction}`
                      : node?.kind === 'particle'
                        ? `${node.color}:${node.motion}:${node.frameCount}:${node.frameTicks}:${node.speed}:${node.emitterKind}:${node.emitterTargetUuid}`
                        : node?.kind === 'sound'
                          ? `${node.category}:${node.durationMs}:${node.volume}:${node.pitch}:${node.musicDisc}`
                          : node?.kind === 'gui_screen'
                            ? `${node.cols}:${node.rows}:${JSON.stringify(node.slots)}:${node.playerInventory}:${node.backgroundRef}`
                            : node?.kind === 'machine'
                              ? `${node.preset}:${node.slotCount}:${node.inputSlot}:${node.fuelSlot}:${node.outputSlot}:${node.processes.length}:${node.comparator}:${node.guiRef}`
                              : node?.kind === 'dimension'
                                ? `${node.skyColor}:${node.fogColor}:${node.ambientColor}:${node.hasSkylight}:${node.hasCeiling}:${node.hasFixedTime}:${node.generator}:${node.portalBlock}:${node.topBlock}`
                                : '';
    const key = `${node?.kind ?? 'none'}:${node?.uuid ?? 'none'}:${texKey}:${extra}`;

    // Fast path: same mesh, only pixels changed (paint stroke) -> update texture in place.
    if (key === currentMeshKey && mesh) {
      if (texture && currentDataTexture && texture.uuid === currentTextureUuid) {
        applyPixelsToTexture(currentDataTexture, texture.pixels, texture.size);
      }
      return;
    }

    disposeMesh();
    currentMeshKey = key;
    currentTextureUuid = texture?.uuid ?? '';
    if (scene && node?.kind !== 'biome') {
      scene.background = null;
      scene.fog = null;
    }

    if (currentDataTexture) {
      currentDataTexture.dispose();
      currentDataTexture = null;
    }

    if (!node) {
      spin.visible = false;
      return;
    }
    spin.visible = true;

    if (node.kind === 'biome') {
      if (scene) {
        scene.background = new THREE.Color(
          /^#[0-9a-fA-F]{6}$/.test(node.skyColor) ? node.skyColor : '#78a7ff'
        );
        scene.fog = new THREE.Fog(
          /^#[0-9a-fA-F]{6}$/.test(node.fogColor) ? node.fogColor : '#c0d8ff',
          4.2,
          12.5
        );
      }
      const diorama = buildBiomeDiorama(node);
      mesh = diorama;
      spin.add(diorama);
      if (accentLight) {
        accentLight.intensity = 1.25;
        accentLight.color.set(/^#[0-9a-fA-F]{6}$/.test(node.grassColor) ? node.grassColor : '#79c05a');
      }
      return;
    }

    if (node.kind === 'particle') {
      const emitter = buildParticleEmitter(node);
      mesh = emitter;
      spin.add(emitter);
      if (accentLight) {
        accentLight.intensity = 1.2;
        accentLight.color.set(/^#[0-9a-fA-F]{6}$/.test(node.color) ? node.color : '#ff8a3c');
      }
      return;
    }

    if (node.kind === 'effect') {
      const orb = buildEffectOrb(node);
      mesh = orb;
      spin.add(orb);
      if (accentLight) {
        accentLight.intensity = 1.4;
        accentLight.color.set(/^#[0-9a-fA-F]{6}$/.test(node.color) ? node.color : '#ff8a3c');
      }
      return;
    }

    if (node.kind === 'sound') {
      const visual = buildSoundVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = 1.15;
        accentLight.color.set(soundAccentColor(node.category));
      }
      return;
    }

    if (node.kind === 'gui_screen') {
      const visual = buildGuiVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = 1.2;
        accentLight.color.set(0xffb454);
      }
      return;
    }

    if (node.kind === 'machine') {
      const visual = buildMachineVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = 1.15;
        accentLight.color.set(node.preset === 'tank' ? '#6ed0ff' : node.preset === 'chest' ? '#d9a05a' : '#ffb454');
      }
      return;
    }

    if (node.kind === 'profession') {
      const visual = buildProfessionVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = node.professionKind === 'wandering_trader' ? 1.2 : 1.1;
        accentLight.color.set(node.professionKind === 'wandering_trader' ? '#6fe0d2' : '#ffc66d');
      }
      return;
    }

    if (node.kind === 'redstone') {
      const visual = buildRedstoneVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = node.preset === 'lamp' ? 1.45 : 1.1;
        accentLight.color.set(node.preset === 'observer' ? '#ff6b5a' : '#ffb454');
      }
      return;
    }

    if (node.kind === 'crop') {
      const visual = buildCropVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = 1.25;
        accentLight.color.set(/^#[0-9a-fA-F]{6}$/.test(node.fruitColor) ? node.fruitColor : '#ffb454');
      }
      return;
    }

    if (node.kind === 'fluid') {
      const visual = buildFluidVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = 1.3;
        accentLight.color.set(/^#[0-9a-fA-F]{6}$/.test(node.color) ? node.color : '#6ed0ff');
      }
      return;
    }

    if (node.kind === 'command') {
      const visual = buildCommandVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = 1.3;
        accentLight.color.set(0x9c7bff);
      }
      return;
    }

    if (node.kind === 'advancement') {
      const visual = buildAdvancementVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = 1.35;
        accentLight.color.set(
          node.frame === 'challenge' ? 0xff6b6b : node.frame === 'goal' ? 0xffc857 : 0x9c7bff
        );
      }
      return;
    }

    if (node.kind === 'dimension') {
      const visual = buildDimensionVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = 1.3;
        accentLight.color.set(/^#[0-9a-fA-F]{6}$/.test(node.skyColor) ? node.skyColor : '#78a7ff');
      }
      return;
    }

    if (node.kind === 'config_key') {
      const visual = buildConfigVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = 1.25;
        accentLight.color.set(node.requiresRestart ? 0xff8f8f : 0x4dffbf);
      }
      return;
    }

    if (node.kind === 'direct_java') {
      const visual = buildJavaVisual(node);
      mesh = visual;
      spin.add(visual);
      if (accentLight) {
        accentLight.intensity = 1.25;
        accentLight.color.set(0xffb454);
      }
      return;
    }

    if (node.kind === 'structure') {
      const template = buildStructureTemplate(node);
      mesh = template;
      spin.add(template);
      if (accentLight) {
        accentLight.intensity = 1.1;
        accentLight.color.set(0xffb454);
      }
      return;
    }

    if (node.kind === 'model') {
      currentMeshKey = key;
      const fallback = makeDataTexture(fallbackPixels(16), 16);
      let dataTex = fallback;
      const texNode = node.textureRef ? app.snapshot?.project.nodes[node.textureRef] : null;
      if (texNode && texNode.kind === 'texture') {
        currentDataTexture = makeDataTexture(texNode.pixels, texNode.size);
        dataTex = currentDataTexture;
        fallback.dispose();
      } else {
        currentDataTexture = fallback;
      }
      const mat = new THREE.MeshStandardMaterial({
        map: dataTex,
        roughness: 0.55,
        metalness: 0.18,
        emissive: new THREE.Color(0xffb454),
        emissiveIntensity: 0.08
      });
      const group = new THREE.Group();
      modelElementCount = 0;
      entityModelActive = Boolean(node.entity);
      entityBoneCount = node.bones?.length ?? 0;
      const boneGroups = new Map<string, THREE.Group>();
      if (entityModelActive) {
        for (const bone of node.bones ?? []) {
          const bg = new THREE.Group();
          bg.position.set(bone.pivot[0] / 16 - 0.5, bone.pivot[1] / 16 - 0.5, bone.pivot[2] / 16 - 0.5);
          group.add(bg);
          boneGroups.set(bone.name, bg);
          entityBoneBases.set(bone.name, bg.position.clone());
        }
        group.scale.setScalar(0.72);
        entityIdleRoot = group;
        entityIdleHead = boneGroups.get('head') ?? null;
        entityBoneGroups = boneGroups;
        entityAnimations = (node.animations ?? []) as any[];
        entityAnimationKeyframes = entityAnimations.reduce(
          (sum, clip) => sum + (clip.tracks ?? []).reduce((s2: number, tr: any) => s2 + (tr.keyframes?.length ?? 0), 0),
          0
        );
      }
      for (const el of node.elements) {
        const size = new THREE.Vector3(
          Math.max(0.02, (el.to[0] - el.from[0]) / 16),
          Math.max(0.02, (el.to[1] - el.from[1]) / 16),
          Math.max(0.02, (el.to[2] - el.from[2]) / 16)
        );
        const mid = new THREE.Vector3(
          (el.from[0] + el.to[0]) / 32 - 0.5,
          (el.from[1] + el.to[1]) / 32 - 0.5,
          (el.from[2] + el.to[2]) / 32 - 0.5
        );
        const geo = new THREE.BoxGeometry(size.x, size.y, size.z);
        const parentBone = el.bone ? boneGroups.get(el.bone) ?? null : null;
        const parentGroup = parentBone ?? group;
        const parentOffset = parentBone ? parentBone.position : new THREE.Vector3();
        let meshPos = mid.clone().sub(parentOffset);
        if (el.rotation && (el.rotation[0] || el.rotation[1] || el.rotation[2])) {
          const origin = el.origin ?? [8, 8, 8];
          const pivot = new THREE.Vector3(
            origin[0] / 16 - 0.5,
            origin[1] / 16 - 0.5,
            origin[2] / 16 - 0.5
          );
          geo.translate(mid.x - pivot.x, mid.y - pivot.y, mid.z - pivot.z);
          meshPos = pivot.clone().sub(parentOffset);
          const piece = new THREE.Mesh(geo, mat);
          piece.position.copy(meshPos);
          piece.rotation.set(
            (el.rotation[0] * Math.PI) / 180,
            (el.rotation[1] * Math.PI) / 180,
            (el.rotation[2] * Math.PI) / 180
          );
          piece.castShadow = true;
          piece.receiveShadow = true;
          parentGroup.add(piece);
        } else {
          const piece = new THREE.Mesh(geo, mat);
          piece.position.copy(meshPos);
          piece.castShadow = true;
          piece.receiveShadow = true;
          parentGroup.add(piece);
        }
        modelElementCount += 1;
      }
      mesh = group;
      spin.add(group);
      if (accentLight) {
        accentLight.intensity = 1.0;
        accentLight.color.set(0xffb454);
      }
      return;
    }

    if (node.kind === 'mob') {
      currentMeshKey = key;
      const fallback = makeDataTexture(fallbackPixels(16), 16);
      let mobTex: THREE.DataTexture = fallback;
      if (texture) {
        currentDataTexture = makeDataTexture(texture.pixels, texture.size);
        mobTex = currentDataTexture;
        fallback.dispose();
      } else {
        currentDataTexture = fallback;
      }
      const mat = new THREE.MeshStandardMaterial({
        map: mobTex,
        roughness: 0.6,
        metalness: 0.16,
        emissive: new THREE.Color(node.behavior === 'hostile' ? 0x7a2a10 : 0x1a2a44),
        emissiveIntensity: 0.18
      });
      const group = new THREE.Group();
      const w = Math.min(1.6, Math.max(0.3, node.width));
      const h = Math.min(2.4, Math.max(0.4, node.height));
      const addBox = (sx: number, sy: number, sz: number, x: number, y: number, z: number) => {
        const piece = new THREE.Mesh(new THREE.BoxGeometry(sx, sy, sz), mat);
        piece.position.set(x, y, z);
        piece.castShadow = true;
        piece.receiveShadow = true;
        group.add(piece);
      };
      addBox(w * 0.72, h * 0.48, w * 0.55, 0, -0.02, 0);
      addBox(w * 0.52, h * 0.3, w * 0.48, 0, h * 0.36, 0);
      addBox(w * 0.17, h * 0.22, w * 0.17, -w * 0.22, -h * 0.35, 0);
      addBox(w * 0.17, h * 0.22, w * 0.17, w * 0.22, -h * 0.35, 0);
      addBox(w * 0.15, h * 0.2, w * 0.15, -w * 0.26, h * 0.02, 0);
      addBox(w * 0.15, h * 0.2, w * 0.15, w * 0.26, h * 0.02, 0);
      mesh = group;
      spin.add(group);
      if (accentLight) {
        accentLight.intensity = node.behavior === 'hostile' ? 1.3 : 0.85;
        accentLight.color.set(node.behavior === 'hostile' ? 0xff7a3c : 0x7fb2ff);
      }
      return;
    }

    if (node.kind === 'armor_set') {
      currentMeshKey = key;
      const stand = buildArmorStand(node);
      mesh = stand;
      spin.add(stand);
      if (accentLight) {
        accentLight.intensity = 1.35;
        accentLight.color.set(0xffa24a);
      }
      return;
    }

    let dataTex: THREE.DataTexture | null = null;
    if (texture) {
      currentDataTexture = makeDataTexture(texture.pixels, texture.size);
      dataTex = currentDataTexture;
    } else {
      currentDataTexture = makeDataTexture(fallbackPixels(16), 16);
      dataTex = currentDataTexture;
    }

    let built: THREE.Mesh;
    if (node.kind === 'block') {
      const light = Math.max(0, Math.min(15, node.light ?? 0));
      const hardness = Math.max(0, Math.min(100, node.hardness ?? 3));
      const roughness = Math.max(0.3, 0.94 - (hardness / 100) * 0.48);
      const metalness = Math.min(0.3, 0.06 + (hardness / 100) * 0.16);
      const material = new THREE.MeshStandardMaterial({
        map: dataTex,
        roughness,
        metalness,
        emissive: new THREE.Color(light > 0 ? 0xffa24a : 0x000000),
        emissiveIntensity: light > 0 ? (light / 15) * 0.75 : 0,
        emissiveMap: light > 0 ? dataTex : null
      });
      currentMaterial = material;
      const geo = new THREE.BoxGeometry(1.06, 1.06, 1.06, 2, 2, 2);
      built = new THREE.Mesh(geo, material);
      built.castShadow = true;
      built.receiveShadow = true;
      built.rotation.y = 0;
      if (accentLight) {
        accentLight.intensity = light > 0 ? 1.5 + (light / 15) * 11 : 0.55;
        accentLight.color.set(light > 0 ? 0xff9a3c : 0x7fb2ff);
        accentLight.position.set(1.2, 0.55 + (light / 15) * 2.2, 1.6);
      }
      if (pedestalRing) {
        (pedestalRing.material as THREE.MeshBasicMaterial).color.set(0xffb454);
      }
    } else if (node.kind === 'item') {
      const edge = new THREE.MeshStandardMaterial({ color: 0x1a2230, roughness: 0.62, metalness: 0.35 });
      const face = new THREE.MeshStandardMaterial({
        map: dataTex,
        roughness: 0.58,
        metalness: 0.1,
        emissive: new THREE.Color(node.glint ? 0x7a5220 : 0x000000),
        emissiveIntensity: node.glint ? 0.32 : 0
      });
      currentMaterial = face;
      currentExtraMaterials = [edge];
      const geo = new THREE.BoxGeometry(0.96, 0.96, 0.11);
      // 6 material groups: +x, -x, +y, -y, +z, -z; texture on front/back faces.
      built = new THREE.Mesh(geo, [edge, edge, edge, edge, face, face]);
      built.castShadow = true;
      built.receiveShadow = true;
      applyItemPose(built);
      if (accentLight) {
        accentLight.intensity = 0.9;
        accentLight.color.set(0xffb454);
      }
    } else {
      const material = new THREE.MeshStandardMaterial({
        map: dataTex,
        roughness: 0.7,
        metalness: 0.15,
        emissive: new THREE.Color(0xffb454),
        emissiveIntensity: 0.12
      });
      currentMaterial = material;
      const geo = new THREE.BoxGeometry(0.94, 0.94, 0.12);
      built = new THREE.Mesh(geo, material);
      built.castShadow = true;
      built.receiveShadow = true;
    }
    mesh = built;
    spin.add(built);
  }

  function resetCamera() {
    flight = null;
    targetAz = DEFAULT.az;
    targetPolar = DEFAULT.polar;
    targetDist = DEFAULT.dist;
    autoRotate = true;
    interactionPauseUntil = 0;
  }

  function flyTo(params: { az: number; polar: number; dist: number }, duration = 700) {
    flight = {
      fromAz: az,
      toAz: params.az,
      fromPolar: polar,
      toPolar: params.polar,
      fromDist: dist,
      toDist: params.dist,
      start: performance.now(),
      duration
    };
    targetAz = params.az;
    targetPolar = params.polar;
    targetDist = params.dist;
  }

  function flightTo(name: string) {
    switch (name) {
      case 'front':
        flyTo({ az: 0, polar: 1.16, dist: 3.2 });
        break;
      case 'back':
        flyTo({ az: Math.PI, polar: 1.16, dist: 3.4 });
        break;
      case 'right':
        flyTo({ az: 1.35, polar: 1.12, dist: 3.4 });
        break;
      case 'left':
        flyTo({ az: -1.35, polar: 1.12, dist: 3.4 });
        break;
      case 'top':
        flyTo({ az: 0.55, polar: 0.44, dist: 3.9 });
        break;
      case 'close':
      case 'focus':
        flyTo({ az: 0.6, polar: 1.12, dist: 3.0 });
        break;
      case 'reset':
        resetCamera();
        break;
      default:
        flyTo({ az: 0.72, polar: 1.08, dist: 4.25 });
    }
  }

  function focusObject(uuid: string) {
    app.select(uuid);
    const node = app.node(uuid);
    const targetNode = node?.kind === 'recipe' ? app.node(node.result) : node;
    if (targetNode?.kind === 'block') flyTo({ az: 0.78, polar: 1.05, dist: 4.15 });
    else flyTo({ az: 0.6, polar: 1.12, dist: 3.4 });
  }

  onMount(() => {
    if (!host) return;
    if (typeof localStorage !== 'undefined' && localStorage.getItem('blockia.skipPreview3d') === '1') {
      return;
    }
    basePixelRatio = Math.min(window.devicePixelRatio || 1, 2);
    if (app.weakMode) basePixelRatio = Math.min(basePixelRatio, 1);
    const rendererInstance = new THREE.WebGLRenderer({
      antialias: true,
      alpha: true,
      preserveDrawingBuffer: true,
      powerPreference: 'high-performance'
    });
    renderer = rendererInstance;
    rendererInstance.setPixelRatio(basePixelRatio);
    rendererInstance.setSize(host.clientWidth || 800, host.clientHeight || 600, false);
    rendererInstance.shadowMap.enabled = !app.weakMode;
    rendererInstance.shadowMap.type = THREE.PCFSoftShadowMap;
    rendererInstance.toneMapping = THREE.ACESFilmicToneMapping;
    rendererInstance.toneMappingExposure = 1.06;
    rendererInstance.outputColorSpace = THREE.SRGBColorSpace;
    rendererInstance.domElement.style.width = '100%';
    rendererInstance.domElement.style.height = '100%';
    rendererInstance.domElement.style.display = 'block';
    host.appendChild(rendererInstance.domElement);

    const sceneInstance = new THREE.Scene();
    scene = sceneInstance;
    camera = new THREE.PerspectiveCamera(34, 1, 0.1, 60);

    const hemi = new THREE.HemisphereLight(0xc6dcff, 0x1d150f, 0.62);
    sceneInstance.add(hemi);

    const key = new THREE.DirectionalLight(0xfff0d2, 2.5);
    key.position.set(2.8, 4.4, 3.1);
    key.castShadow = true;
    key.shadow.mapSize.set(1024, 1024);
    key.shadow.camera.near = 0.5;
    key.shadow.camera.far = 14;
    key.shadow.camera.left = -2.4;
    key.shadow.camera.right = 2.4;
    key.shadow.camera.top = 2.8;
    key.shadow.camera.bottom = -2.2;
    key.shadow.bias = -0.0006;
    key.shadow.radius = 3;
    sceneInstance.add(key);

    const fill = new THREE.DirectionalLight(0x6ea8ff, 0.55);
    fill.position.set(-2.8, 1.3, 2.2);
    sceneInstance.add(fill);

    const rim = new THREE.PointLight(0xff8c32, 18, 14, 2);
    rim.position.set(-2.2, 1.7, -2.3);
    sceneInstance.add(rim);

    const accent = new THREE.PointLight(0xffb454, 0.8, 10, 2);
    accent.position.set(1.2, 0.55, 1.6);
    sceneInstance.add(accent);
    accentLight = accent;

    const floor = new THREE.Mesh(
      new THREE.CircleGeometry(7, 64),
      new THREE.MeshStandardMaterial({ color: 0x0b111a, roughness: 0.94, metalness: 0.08 })
    );
    floor.rotation.x = -Math.PI / 2;
    floor.receiveShadow = true;
    sceneInstance.add(floor);

    const pedestal = new THREE.Mesh(
      new THREE.CylinderGeometry(1.32, 1.46, 0.16, 56),
      new THREE.MeshStandardMaterial({ color: 0x172233, roughness: 0.62, metalness: 0.35 })
    );
    pedestal.position.y = 0.08;
    pedestal.castShadow = true;
    pedestal.receiveShadow = true;
    sceneInstance.add(pedestal);

    const topDisc = new THREE.Mesh(
      new THREE.CylinderGeometry(1.22, 1.22, 0.02, 56),
      new THREE.MeshStandardMaterial({ color: 0x1f2d41, roughness: 0.48, metalness: 0.45 })
    );
    topDisc.position.y = 0.165;
    topDisc.receiveShadow = true;
    sceneInstance.add(topDisc);

    const ring = new THREE.Mesh(
      new THREE.TorusGeometry(1.3, 0.014, 8, 72),
      new THREE.MeshBasicMaterial({ color: 0xffb454, transparent: true, opacity: 0.72 })
    );
    ring.rotation.x = Math.PI / 2;
    ring.position.y = 0.175;
    sceneInstance.add(ring);
    pedestalRing = ring;

    // Loose dust motes (bounded count, original procedural points).
    const dustCount = app.weakMode ? 0 : 42;
    if (dustCount > 0) {
      const positions = new Float32Array(dustCount * 3);
      for (let i = 0; i < dustCount; i++) {
        positions[i * 3] = (Math.random() - 0.5) * 5.2;
        positions[i * 3 + 1] = 0.35 + Math.random() * 2.9;
        positions[i * 3 + 2] = (Math.random() - 0.5) * 4.2;
      }
      dustBase = positions.slice();
      const geo = new THREE.BufferGeometry();
      geo.setAttribute('position', new THREE.BufferAttribute(positions, 3));
      const mat = new THREE.PointsMaterial({
        color: 0xffcf8a,
        size: 0.022,
        transparent: true,
        opacity: 0.42,
        depthWrite: false,
        blending: THREE.AdditiveBlending
      });
      dust = new THREE.Points(geo, mat);
      sceneInstance.add(dust);
    }

    spin = new THREE.Group();
    spin.position.y = 0.62;
    sceneInstance.add(spin);

    const canvas = rendererInstance.domElement;
    canvas.style.touchAction = 'none';
    canvas.setAttribute('aria-label', 'پیش‌نمایش سه‌بعدی زنده');

    canvas.addEventListener('pointerdown', (e) => {
      dragging = true;
      lastX = e.clientX;
      lastY = e.clientY;
      lastPointerUp = performance.now();
      autoRotate = false;
      canvas.setPointerCapture(e.pointerId);
      canvas.style.cursor = 'grabbing';
    });
    canvas.addEventListener('pointermove', (e) => {
      if (!dragging) return;
      const dx = e.clientX - lastX;
      const dy = e.clientY - lastY;
      lastX = e.clientX;
      lastY = e.clientY;
      flight = null;
      targetAz -= dx * 0.0085;
      targetPolar = Math.min(1.48, Math.max(0.32, targetPolar - dy * 0.0065));
      az = targetAz;
      polar = targetPolar;
      lastPointerUp = performance.now();
    });
    const endDrag = (e: PointerEvent) => {
      dragging = false;
      lastPointerUp = performance.now();
      interactionPauseUntil = performance.now() + 4500;
      canvas.style.cursor = 'grab';
      if (canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
    };
    canvas.addEventListener('pointerup', endDrag);
    canvas.addEventListener('pointercancel', endDrag);
    canvas.addEventListener(
      'wheel',
      (e) => {
        e.preventDefault();
        flight = null;
        targetDist = Math.min(5.8, Math.max(2.0, targetDist + e.deltaY * 0.0016));
        interactionPauseUntil = performance.now() + 3500;
      },
      { passive: false }
    );
    canvas.addEventListener('dblclick', () => resetCamera());
    canvas.style.cursor = 'grab';

    const resize = () => {
      if (!host || !renderer || !camera) return;
      const w = Math.max(1, host.clientWidth);
      const h = Math.max(1, host.clientHeight);
      renderer.setSize(w, h, false);
      camera.aspect = w / h;
      // Shift the scene slightly left so the object sits in the visible canvas
      // beside the floating inspector panel.
      const overlap = panelOpen ? Math.min(166, w * 0.14) : 0;
      if (overlap > 0) camera.setViewOffset(w, h, overlap, 0, w, h);
      else camera.clearViewOffset();
      camera.updateProjectionMatrix();
    };
    resize();
    resizeObserver = new ResizeObserver(resize);
    resizeObserver.observe(host);

    const previewApi = {
      flightTo,
      focusObject,
      focus_object: focusObject,
      resetCamera,
      getMetrics: () => ({ ...metrics, qualityScale, actualPixelRatio: renderer?.getPixelRatio() ?? 1 }),
      getFps: () => metrics.fps,
      getCamera: () => ({ az, polar, dist, targetAz, targetPolar, targetDist }),
      getBlockVisual: () => ({
        lightIntensity: accentLight?.intensity ?? 0,
        lightY: accentLight?.position.y ?? 0,
        roughness: currentMaterial?.roughness ?? 0,
        metalness: currentMaterial?.metalness ?? 0,
        emissiveIntensity: currentMaterial?.emissiveIntensity ?? 0
      }),
      getSceneStats: () => ({
        calls: renderer?.info.render.calls ?? 0,
        triangles: renderer?.info.render.triangles ?? 0,
        geometries: renderer?.info.memory.geometries ?? 0,
        textures: renderer?.info.memory.textures ?? 0
      }),
      getParticleVisual: () => ({
        active: particleEmitterActive,
        motion: particleEmitterMotion,
        speed: particleEmitterSpeed,
        frameCount: particleEmitterFrameCount,
        frameTicks: particleEmitterFrameTicks,
        totalTicks: particleEmitterFrameCount * particleEmitterFrameTicks,
        currentFrame: particleEmitterFrame,
        ageTicks: Math.floor(particleEmitterAge),
        particles: particleEmitterNodes.length
      }),
      getSoundVisual: () => ({
        active: soundActive,
        category: soundCategory,
        bars: soundBars.length
      }),
      getGuiVisual: () => ({
        active: guiActive,
        cols: guiCols,
        rows: guiRows,
        containerSlots: guiContainerSlots,
        playerSlots: guiPlayerSlots
      }),
      getMachineVisual: () => ({
        active: machineActive,
        preset: machinePreset,
        slotCount: machineSlotCount,
        processes: machineProcesses
      }),
      captureScreenshot: () => {
        if (!renderer || !scene || !camera) return null;
        renderer.render(scene, camera);
        return renderer.domElement.toDataURL('image/png');
      },
      getProfessionVisual: () => ({
        active: professionActive,
        kind: professionKind,
        trades: professionTrades,
        levels: professionLevels,
        workstation: professionWorkstation,
        parts: professionParts
      }),
      getRedstoneVisual: () => ({
        active: redstoneActive,
        preset: redstonePreset,
        power: redstonePower,
        threshold: redstoneThreshold,
        lit: redstoneLit,
        parts: redstoneParts,
        wires: redstoneWireMeshes.length
      }),
      getCropVisual: () => ({
        active: cropActive,
        stages: cropStages,
        age: cropAge,
        maxAge: cropMaxAge,
        growthSpeed: cropGrowthSpeed,
        lightNeed: cropLightNeed,
        bonemeal: cropBonemeal,
        drops: cropDrops,
        mature: cropAge >= cropMaxAge
      }),
      getFluidVisual: () => ({
        active: fluidActive,
        color: fluidColor,
        viscosity: fluidViscosity,
        frames: fluidFrames,
        frameTicks: fluidFrameTicks,
        blockForm: fluidBlockForm,
        bucket: fluidBucket,
        waves: fluidWaves.length,
        wavePhase: Number(fluidWaveOffset.toFixed(3))
      }),
      getCommandVisual: () => ({
        active: commandActive,
        literal: commandLiteral,
        permission: commandPermission,
        branches: commandBranches,
        args: commandArgs,
        floaters: commandFloaters.length
      }),
      getAdvancementVisual: () => ({
        active: advancementActive,
        id: advancementId,
        frame: advancementFrame,
        triggerKind: advancementTrigger,
        rewardXp: advancementXp,
        recipes: advancementRecipes,
        parts: advancementParts
      }),
      getDimensionVisual: () => ({
        active: dimensionActive,
        id: dimensionId,
        skyColor: dimensionSky,
        fogColor: dimensionFog,
        skylight: dimensionSkylight,
        ceiling: dimensionCeiling,
        fixedTime: dimensionFixedTime,
        scale: dimensionScale,
        portal: dimensionPortal,
        generator: dimensionGenerator,
        parts: dimensionParts
      }),
      getConfigVisual: () => ({
        active: configActive,
        key: configKey,
        valueType: configType,
        side: configSide,
        requiresRestart: configRestart,
        range: configRange,
        parts: configParts
      }),
      getJavaVisual: () => ({
        active: javaActive,
        className: javaClass,
        packageName: javaPackage,
        lines: javaLines,
        boundaryOk: javaBoundary,
        errors: javaErrors,
        parts: javaParts
      }),
      getArmorVisual: () => ({
        selectedKind: app.selectedNode()?.kind ?? null,
        pieces: armorPieceCount,
        textures: currentArmorTextures.length
      }),
      getModelVisual: () => ({
        selectedKind: app.selectedNode()?.kind ?? null,
        elements: modelElementCount,
        entityModel: entityModelActive,
        bones: entityBoneCount,
        idleOffset: Number(entityIdleOffset.toFixed(4)),
        headYaw: Number(entityHeadYaw.toFixed(4)),
        animationClip: entityAnimationClip,
        animationLength: Number(entityAnimationLength.toFixed(4)),
        animationTime: Number(entityAnimationTime.toFixed(4)),
        animationPlaying: app.animationPlaying,
        animationSpeed: app.animationSpeed,
        animationKeyframes: entityAnimationKeyframes,
        animatedBones: entityAnimatedBones,
        animations: entityAnimations.length
      })
    };
    (window as unknown as { __blockiaPreview?: unknown }).__blockiaPreview = previewApi;
    const onCameraEvent = (ev: Event) => {
      const detail = (ev as CustomEvent).detail;
      if (typeof detail === 'string') flightTo(detail);
    };
    window.addEventListener('blockia:camera', onCameraEvent);

    const clock = new THREE.Clock();
    const paramNames = ['az', 'polar', 'dist'] as const;
    void paramNames;

    const animate = (now: number) => {
      if (disposed) return;
      raf = requestAnimationFrame(animate);
      const dt = Math.min(0.05, clock.getDelta());
      const elapsed = clock.elapsedTime;

      // Adaptive quality: measure frame time, adjust pixel ratio within budget.
      if (lastFrameTime > 0 && now - lastFrameTime > 0 && !document.hidden) {
        const frameMs = now - lastFrameTime;
        frameAccum += frameMs;
        frameCount += 1;
      }
      lastFrameTime = now;
      if (now - lastQualityCheck > 900 && frameCount > 8) {
        const avgMs = frameAccum / frameCount;
        fps = 1000 / Math.max(1, avgMs);
        metrics.fps = Number(fps.toFixed(1));
        metrics.samples += 1;
        metrics.maxFps = Math.max(metrics.maxFps, metrics.fps);
        // Only throttle when frame time is clearly over budget; keep headroom small.
        if (fps < 46 && qualityScale > 0.62) {
          qualityScale = Math.max(0.62, qualityScale - 0.12);
          renderer?.setPixelRatio(basePixelRatio * qualityScale);
          if (renderer && fps < 34) renderer.shadowMap.enabled = false;
        } else if (fps > 57 && qualityScale < 1) {
          qualityScale = Math.min(1, qualityScale + 0.05);
          renderer?.setPixelRatio(basePixelRatio * qualityScale);
        }
        metrics.qualityScale = Number(qualityScale.toFixed(2));
        frameAccum = 0;
        frameCount = 0;
        lastQualityCheck = now;
      }

      if (flight && camera) {
        const t = Math.min(1, (now - flight.start) / flight.duration);
        const e = t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2;
        az = flight.fromAz + (flight.toAz - flight.fromAz) * e;
        polar = flight.fromPolar + (flight.toPolar - flight.fromPolar) * e;
        dist = flight.fromDist + (flight.toDist - flight.fromDist) * e;
        if (t >= 1) flight = null;
      } else {
        az += (targetAz - az) * Math.min(1, dt * 9);
        polar += (targetPolar - polar) * Math.min(1, dt * 9);
        dist += (targetDist - dist) * Math.min(1, dt * 7);
      }

      if (spin) {
        if (!dragging && autoRotate && now > interactionPauseUntil) {
          spin.rotation.y += dt * 0.34;
        } else if (!dragging && !autoRotate && now > interactionPauseUntil && lastPointerUp > 0) {
          autoRotate = true;
        }
      }

      if (dust && dustBase) {
        const pos = dust.geometry.getAttribute('position') as THREE.BufferAttribute;
        const arr = pos.array as Float32Array;
        for (let i = 0; i < arr.length / 3; i++) {
          arr[i * 3 + 1] = dustBase[i * 3 + 1] + Math.sin(elapsed * 0.6 + i) * 0.12;
          arr[i * 3] = dustBase[i * 3] + Math.sin(elapsed * 0.25 + i * 1.7) * 0.08;
        }
        pos.needsUpdate = true;
      }
      if (entityIdleRoot) {
        const clip =
          entityAnimations.find((a) => a.name === app.animationClip) ??
          entityAnimations.find((a) => a.looped) ??
          entityAnimations[0] ??
          null;
        if (clip) {
          entityAnimationClip = clip.name;
          entityAnimationLength = Number(clip.length);
          const key = `${clip.name}:${entityAnimationLength}:${app.animationPlaying}:${app.animationSpeed}`;
          if (key !== entityLastClipKey) {
            if (!app.animationPlaying) entityPausedTime = entityAnimationTime;
            entityLastClipKey = key;
          }
          if (app.animationPlaying) {
            const speed = Math.max(0.05, app.animationSpeed);
            const raw = elapsed * speed;
            const t = clip.looped
              ? raw % entityAnimationLength
              : Math.min(entityAnimationLength, raw);
            entityAnimationTime = t;
          } else {
            entityAnimationTime = Math.min(entityPausedTime, entityAnimationLength);
          }
          const t = entityAnimationTime;
          let animatedBones = 0;
          for (const boneName of entityBoneGroups.keys()) {
            const bg = entityBoneGroups.get(boneName)!;
            const base = entityBoneBases.get(boneName)!;
            bg.rotation.set(0, 0, 0);
            bg.position.copy(base);
          }
          for (const track of clip.tracks ?? []) {
            const bg = entityBoneGroups.get(track.bone);
            if (!bg) continue;
            const kfs = [...(track.keyframes ?? [])].sort((a, b) => a.time - b.time);
            if (kfs.length === 0) continue;
            const ease = (kind: string, u: number) => {
              if (kind === 'ease_in') return u * u;
              if (kind === 'ease_out') return 1 - (1 - u) * (1 - u);
              if (kind === 'ease_in_out') return u < 0.5 ? 2 * u * u : 1 - Math.pow(-2 * u + 2, 2) / 2;
              return u;
            };
            let a = kfs[0];
            let b = kfs[kfs.length - 1];
            let u = 0;
            if (t <= kfs[0].time) {
              a = kfs[0];
              b = kfs[0];
            } else if (t >= kfs[kfs.length - 1].time) {
              a = kfs[kfs.length - 1];
              b = kfs[kfs.length - 1];
            } else {
              for (let ki = 0; ki < kfs.length - 1; ki++) {
                if (t >= kfs[ki].time && t <= kfs[ki + 1].time) {
                  a = kfs[ki];
                  b = kfs[ki + 1];
                  const span = Math.max(1e-6, b.time - a.time);
                  u = ease(a.easing, (t - a.time) / span);
                  break;
                }
              }
            }
            const lerp = (x: number, y: number) => x + (y - x) * u;
            bg.rotation.set(
              (lerp(a.rotation[0], b.rotation[0]) * Math.PI) / 180,
              (lerp(a.rotation[1], b.rotation[1]) * Math.PI) / 180,
              (lerp(a.rotation[2], b.rotation[2]) * Math.PI) / 180
            );
            const base = entityBoneBases.get(track.bone);
            if (base) {
              const pa = a.position ?? [0, 0, 0];
              const pb = b.position ?? [0, 0, 0];
              bg.position.set(
                base.x + lerp(pa[0], pb[0]) / 16,
                base.y + lerp(pa[1], pb[1]) / 16,
                base.z + lerp(pa[2], pb[2]) / 16
              );
            }
            animatedBones += 1;
          }
          entityAnimatedBones = animatedBones;
          entityHeadYaw = entityBoneGroups.get('head')?.rotation.y ?? 0;
          entityIdleOffset = entityBoneGroups.get('body')?.rotation.x ?? 0;
        } else {
          entityAnimationClip = '';
          entityAnimationLength = 0;
          entityAnimationTime = 0;
          entityAnimatedBones = 0;
          const bob = Math.sin(elapsed * 2.1) * 0.035;
          entityIdleRoot.position.y = bob;
          entityIdleOffset = bob;
          if (entityIdleHead) {
            entityHeadYaw = Math.sin(elapsed * 1.5) * 0.16;
            entityIdleHead.rotation.y = entityHeadYaw;
            entityIdleHead.rotation.x = Math.sin(elapsed * 0.9) * 0.045;
          }
        }
      }
      if (particleEmitterActive && particleEmitterNodes.length > 0) {
        particleEmitterAge = elapsed * 20;
        particleEmitterFrame =
          Math.floor(particleEmitterAge / particleEmitterFrameTicks) % particleEmitterFrameCount;
        const count = particleEmitterNodes.length;
        for (let i = 0; i < count; i += 1) {
          const m = particleEmitterNodes[i];
          const phase = ((elapsed * Math.max(0.05, particleEmitterSpeed * 12) + i / count) % 1 + 1) % 1;
          const spread = (i % 5) * 0.17 - 0.34;
          if (particleEmitterMotion === 0) {
            m.position.set(spread * (0.45 + phase * 0.4), 0.18 + phase * 1.15, Math.sin(i * 1.7) * 0.22);
          } else if (particleEmitterMotion === 1) {
            m.position.set(spread * (0.5 + (1 - phase) * 0.4), 1.33 - phase * 1.1, Math.cos(i * 1.7) * 0.22);
          } else if (particleEmitterMotion === 2) {
            const angle = elapsed * (1.0 + particleEmitterSpeed * 18) + i * 2.1;
            const radius = 0.22 + phase * 0.48;
            m.position.set(Math.cos(angle) * radius, 0.2 + phase * 1.0, Math.sin(angle) * radius);
          } else {
            const angle = i * 2.399 + elapsed * 0.3;
            const dist = phase * 0.92;
            m.position.set(Math.cos(angle) * dist, 0.55 + phase * 0.42, Math.sin(angle) * dist);
          }
          m.rotation.y = elapsed * 1.4 + i;
          const scale = 0.7 + 0.4 * Math.sin(phase * Math.PI);
          m.scale.setScalar(scale);
          (m.material as THREE.MeshBasicMaterial).opacity = 0.95 * (1 - phase * 0.75);
        }
      }
      if (machineActive && machineGroup) {
        machineGroup.position.y = 0.05 + Math.sin(elapsed * 1.8) * 0.03;
        machineGroup.rotation.y = Math.sin(elapsed * 0.6) * 0.14;
        for (const child of machineGroup.children) {
          if (child.userData.spin) child.rotation.z = elapsed * 1.4;
        }
      }
      if (professionActive && professionGroup) {
        professionGroup.position.y = 0.12 + Math.sin(elapsed * 1.8) * 0.03;
        professionGroup.rotation.y = Math.sin(elapsed * 0.5) * 0.18;
        if (professionCoin) professionCoin.rotation.z = elapsed * 1.7;
        if (professionEmblemMat) {
          professionEmblemMat.emissiveIntensity = 0.7 + Math.sin(elapsed * 3.6) * 0.22;
        }
      }
      if (redstoneActive && redstoneGroup) {
        redstoneGroup.position.y = 0.1 + Math.sin(elapsed * 1.7) * 0.025;
        redstoneGroup.rotation.y = Math.sin(elapsed * 0.45) * 0.16;
        if (redstoneLampMat) {
          redstoneLampMat.emissiveIntensity = redstoneLit
            ? 1.45 + Math.sin(elapsed * 4.2) * 0.18
            : 0.22;
        }
        if (redstoneLeverArm) {
          redstoneLeverArm.rotation.x = redstoneLit
            ? -0.62 + Math.sin(elapsed * 2.2) * 0.05
            : 0.55 + Math.sin(elapsed * 2.2) * 0.04;
        }
      }
      if (cropActive && cropGroup) {
        const cycle = Math.max(1.8, 4.2 - cropGrowthSpeed * 0.28);
        const pos = (elapsed % cycle) / cycle;
        const age = Math.min(cropMaxAge, Math.floor(pos * (cropMaxAge + 1)));
        cropAge = age;
        const frac = cropMaxAge > 0 ? age / cropMaxAge : 1;
        const grow = 0.2 + frac * 0.8;
        for (let i = 0; i < cropStems.length; i += 1) {
          const stem = cropStems[i];
          const fullH = (stem.userData.fullH as number) || 0.8;
          const baseY = (stem.userData.baseY as number) || 0.2;
          stem.scale.y = Math.max(0.12, grow);
          stem.position.y = baseY + fullH * stem.scale.y * 0.5;
        }
        for (let i = 0; i < cropLeaves.length; i += 1) {
          const leaf = cropLeaves[i];
          const stem = leaf.userData.stem as THREE.Mesh;
          const fullH = (stem.userData.fullH as number) || 0.8;
          const baseY = (stem.userData.baseY as number) || 0.2;
          const yFactor = (leaf.userData.yFactor as number) || 0.55;
          leaf.position.y = baseY + fullH * stem.scale.y * yFactor;
          leaf.scale.setScalar(Math.max(0.22, grow));
          leaf.visible = grow > 0.24;
        }
        const mature = age >= cropMaxAge;
        for (let i = 0; i < cropFruits.length; i += 1) {
          const fruit = cropFruits[i];
          fruit.visible = mature;
          if (mature) {
            const pulse = 1 + Math.sin(elapsed * 3 + i * 1.4) * 0.07;
            fruit.scale.setScalar(pulse);
          }
        }
        cropGroup.rotation.y = Math.sin(elapsed * 0.5) * 0.18;
      }
      if (fluidActive && fluidGroup && fluidWaves.length > 0) {
        fluidWaveOffset = elapsed * (0.6 + fluidViscosity * 0.12);
        for (let i = 0; i < fluidWaves.length; i += 1) {
          const wave = fluidWaves[i];
          const phase = (wave.userData.phase as number) || 0;
          const radius = (wave.userData.radius as number) || 0.3;
          const pulse = 1 + Math.sin(fluidWaveOffset * 2 + phase) * 0.08;
          wave.scale.set(pulse, pulse, 1);
          wave.position.y = 0.89 + Math.sin(fluidWaveOffset * 3 + phase) * 0.025;
          wave.rotation.z = Math.sin(fluidWaveOffset + phase) * 0.08;
          void radius;
        }
        for (const child of fluidGroup.children) {
          if (child.userData.bob) child.position.y = 0.48 + Math.sin(elapsed * 1.8) * 0.03;
        }
        fluidGroup.rotation.y = Math.sin(elapsed * 0.45) * 0.12;
      }
      if (javaActive && javaGroup) {
        javaGroup.rotation.y = Math.sin(elapsed * 0.42) * 0.16;
        javaGroup.position.y = -0.04 + Math.sin(elapsed * 1.35) * 0.022;
      }
      if (configActive && configGroup) {
        configGroup.rotation.y = Math.sin(elapsed * 0.45) * 0.14;
        configGroup.position.y = -0.04 + Math.sin(elapsed * 1.3) * 0.02;
      }
      if (dimensionActive && dimensionGroup) {
        dimensionGroup.rotation.y = Math.sin(elapsed * 0.4) * 0.14;
        if (dimensionPortalMat) {
          dimensionPortalMat.emissiveIntensity = 0.55 + Math.sin(elapsed * 2.2) * 0.22;
        }
        if (dimensionOrb) {
          dimensionOrb.position.y = 1.56 + Math.sin(elapsed * 1.2) * 0.06;
        }
      }
      if (advancementActive && advancementGroup) {
        advancementGroup.rotation.y = Math.sin(elapsed * 0.45) * 0.16;
        advancementGroup.position.y = -0.04 + Math.sin(elapsed * 1.4) * 0.025;
      }
      if (commandActive && commandGroup && commandFloaters.length > 0) {
        for (let i = 0; i < commandFloaters.length; i += 1) {
          const cube = commandFloaters[i];
          const phase = (cube.userData.phase as number) || 0;
          cube.position.y = 1.5 + Math.sin(elapsed * 1.6 + phase) * 0.09;
          cube.rotation.y = elapsed * 0.9 + phase;
          cube.rotation.x = elapsed * 0.5 + phase;
        }
        commandGroup.rotation.y = Math.sin(elapsed * 0.5) * 0.13;
      }
      if (guiActive && guiGroup) {
        guiGroup.position.y = 0.66 + Math.sin(elapsed * 1.4) * 0.04;
        guiGroup.rotation.y = Math.sin(elapsed * 0.7) * 0.16;
      }
      if (soundActive && soundBars.length > 0) {
        for (let i = 0; i < soundBars.length; i += 1) {
          const bar = soundBars[i];
          const baseH = (bar.userData.baseH as number) || 0.3;
          const baseY = (bar.userData.baseY as number) || 0.72;
          const pulse = 0.55 + 0.45 * Math.abs(Math.sin(elapsed * 2.4 + i * 0.55));
          bar.scale.y = 0.55 + pulse * 0.75;
          bar.position.y = baseY + (baseH * (bar.scale.y - 1)) * 0.5;
        }
      }
      if (pedestalRing) {
        const mat = pedestalRing.material as THREE.MeshBasicMaterial;
        mat.opacity = 0.58 + Math.sin(elapsed * 1.7) * 0.16;
      }

      if (camera) {
        const sinP = Math.sin(polar);
        camera.position.set(
          lookTarget.x + dist * sinP * Math.sin(az),
          lookTarget.y + dist * Math.cos(polar),
          lookTarget.z + dist * sinP * Math.cos(az)
        );
        camera.lookAt(lookTarget);
      }
      if (renderer && scene && camera) renderer.render(scene, camera);
    };
    raf = requestAnimationFrame(animate);
    live = true;

    return () => {
      disposed = true;
      cancelAnimationFrame(raf);
      resizeObserver?.disconnect();
      window.removeEventListener('blockia:camera', onCameraEvent);
      disposeMesh();
      if (currentDataTexture) currentDataTexture.dispose();
      if (pedestalRing) {
        pedestalRing.geometry.dispose();
        (pedestalRing.material as THREE.Material).dispose();
      }
      if (dust) {
        dust.geometry.dispose();
        (dust.material as THREE.Material).dispose();
      }
      scene?.traverse((obj) => {
        if (obj instanceof THREE.Mesh && obj !== mesh && obj !== pedestalRing) {
          obj.geometry.dispose();
          if (Array.isArray(obj.material)) obj.material.forEach((m) => m.dispose());
          else (obj.material as THREE.Material).dispose();
        }
      });
      renderer?.dispose();
      renderer?.domElement.remove();
      renderer = null;
      scene = null;
      camera = null;
    };
  });

  // React to snapshot/node/texture changes and to panel/weak toggles.
  $effect(() => {
    // Touch state so effect reruns on snapshot changes.
    const snap = app.snapshot;
    const selected = app.selectedUuid;
    const weak = app.weakMode;
    if (!live || !snap || !selected) return;
    rebuildObject();
    if (renderer) {
      renderer.shadowMap.enabled = !weak && qualityScale > 0.72;
      basePixelRatio = Math.min(window.devicePixelRatio || 1, 2);
      if (weak) basePixelRatio = Math.min(basePixelRatio, 1);
      renderer.setPixelRatio(basePixelRatio * qualityScale);
    }
  });

  $effect(() => {
    const mode = app.itemViewMode;
    void mode;
    if (!live || !mesh) return;
    const { node } = previewTarget(app.selectedNode());
    if (node?.kind === 'item') {
      applyItemPose(mesh);
      targetDist = mode === 'handheld' ? 3.55 : 4.25;
    }
  });

  $effect(() => {
    if (!live || !camera || !host) return;
    const w = Math.max(1, host.clientWidth);
    const h = Math.max(1, host.clientHeight);
    const overlap = panelOpen ? Math.min(166, w * 0.14) : 0;
    if (overlap > 0) camera.setViewOffset(w, h, overlap, 0, w, h);
    else camera.clearViewOffset();
    camera.updateProjectionMatrix();
  });

</script>

<div class="preview3d" bind:this={host}>
  <div class="hud">
    <span class="pill accent live-pill">
      <span class="live-dot"></span>
      پیش‌نمایش زنده
    </span>
  </div>
  <div class="hint-bar">
    <Icon name="info" size={12} />
    <span>بکش تا بچرخه، اسکرول کن نزدیک‌تر شی</span>
  </div>
</div>

<style>
  .preview3d {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }
  .preview3d :global(canvas) {
    width: 100% !important;
    height: 100% !important;
    display: block;
    outline: none;
  }
  .hud {
    position: absolute;
    top: 12px;
    left: 12px;
    display: flex;
    gap: 6px;
    z-index: 6;
    pointer-events: none;
  }
  .live-pill {
    background: rgba(12, 18, 27, 0.72);
    backdrop-filter: blur(8px);
  }
  .live-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 8px var(--accent-glow);
    animation: pulse 1.8s ease-in-out infinite;
  }
  .hud .pill {
    background-color: rgba(12, 18, 27, 0.72);
    backdrop-filter: blur(8px);
  }
  .hint-bar {
    position: absolute;
    bottom: 12px;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 3px 10px;
    border-radius: 99px;
    background: rgba(8, 12, 18, 0.55);
    border: 1px solid var(--border);
    color: var(--muted);
    font-size: 10.5px;
    white-space: nowrap;
    z-index: 6;
    pointer-events: none;
    backdrop-filter: blur(8px);
  }
  @keyframes pulse {
    0%,
    100% {
      opacity: 0.55;
      transform: scale(0.85);
    }
    50% {
      opacity: 1;
      transform: scale(1.12);
    }
  }
</style>
