<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    MobBehavior,
    MobDrop,
    MobFieldUpdate,
    MobNode,
    Node,
    SentenceAction,
    SentenceCondition,
    SentenceTrigger,
    SpawnDimension,
    SpawnGroup,
    SpawnLight,
    SpawnTime,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const BEHAVIORS: { id: MobBehavior; label: string; hint: string }[] = [
    { id: 'passive', label: 'آروم (بی‌آزار)', hint: 'خودش کاری به کسی نداره؛ مثل گوسفند.' },
    { id: 'neutral', label: 'خنثی (تا تحریک نشده کاری نداره)', hint: 'تا وقتی اذیتش نکنی آرومه؛ مثل گرگ.' },
    { id: 'hostile', label: 'خطرناک (حمله می‌کنه)', hint: 'به بازیکن نزدیک می‌شه و حمله می‌کنه؛ مثل زامبی.' }
  ];

  const TRIGGERS: { id: SentenceTrigger; label: string }[] = [
    { id: 'player_near', label: 'وقتی بازیکن نزدیک شد' },
    { id: 'damaged', label: 'وقتی آسیب دید' },
    { id: 'low_health', label: 'اگر سلامتی کم شد' },
    { id: 'day', label: 'روزها' },
    { id: 'night', label: 'شب‌ها' },
    { id: 'player_holds_item', label: 'اگر آیتمی دست بازیکن بود' },
    { id: 'every_seconds', label: 'هر چند ثانیه' },
    { id: 'death', label: 'وقتی مرد' },
    { id: 'in_water', label: 'اگر در آب بود' },
    { id: 'in_fire', label: 'اگر در آتش بود' },
    { id: 'near_block', label: 'نزدیک بلوک شد' },
    { id: 'ridden', label: 'وقتی بازیکن سوارش شد' }
  ];
  const ACTIONS: { id: SentenceAction; label: string }[] = [
    { id: 'move_toward', label: 'به سمتش برو' },
    { id: 'flee', label: 'فرار کن' },
    { id: 'attack', label: 'حمله کن' },
    { id: 'play_sound', label: 'صدا دربیار' },
    { id: 'spawn_particle', label: 'ذره پخش کن' },
    { id: 'eat_food', label: 'غذا بخور' },
    { id: 'drink_potion', label: 'معجون بخور' },
    { id: 'retreat', label: 'عقب‌نشینی کن' },
    { id: 'sleep', label: 'بخواب' },
    { id: 'wake_and_wander', label: 'بیدار شو و گشت بزن' },
    { id: 'follow_item', label: 'دنبالش برو' },
    { id: 'give_loot', label: 'لوت بده' },
    { id: 'small_explosion', label: 'انفجار کوچک کن' },
    { id: 'chat_message', label: 'پیام بده' },
    { id: 'swim', label: 'شنا کن' },
    { id: 'jump_out', label: 'بیرون بپر' },
    { id: 'mine_block', label: 'بکنش' },
    { id: 'stand_on_block', label: 'رویش بایست' },
    { id: 'avoid_block', label: 'ازش دوری کن' },
    { id: 'controlled_ride', label: 'کنترل‌پذیر شو' }
  ];
  const CONDITIONS: { id: SentenceCondition; label: string }[] = [
    { id: 'none', label: 'بدون شرط اضافه' },
    { id: 'health_below', label: 'اگر جان کمتر از این مقدار بود' },
    { id: 'night_only', label: 'فقط شب' },
    { id: 'day_only', label: 'فقط روز' }
  ];
  const ALLOWED: Record<SentenceTrigger, SentenceAction[]> = {
    player_near: ['move_toward', 'flee', 'attack'],
    damaged: ['flee', 'attack', 'play_sound', 'spawn_particle'],
    low_health: ['eat_food', 'drink_potion', 'retreat'],
    day: ['sleep'],
    night: ['wake_and_wander'],
    player_holds_item: ['follow_item'],
    every_seconds: ['play_sound', 'spawn_particle', 'give_loot'],
    death: ['give_loot', 'small_explosion', 'chat_message'],
    in_water: ['swim', 'jump_out'],
    in_fire: ['flee'],
    near_block: ['mine_block', 'stand_on_block', 'avoid_block'],
    ridden: ['controlled_ride']
  };

  const SPAWN_GROUPS: { id: SpawnGroup; label: string }[] = [
    { id: 'monster', label: 'هیولا (شب و تاریکی)' },
    { id: 'creature', label: 'جانور (روز و چمن)' },
    { id: 'ambient', label: 'محیطی (خفاش و ماهی)' }
  ];
  const SPAWN_DIMENSIONS: { id: SpawnDimension; label: string }[] = [
    { id: 'overworld', label: 'دنیای معمولی (Overworld)' },
    { id: 'nether', label: 'دوزخ (Nether)' },
    { id: 'end', label: 'پایان (End)' }
  ];
  const SPAWN_TIMES: { id: SpawnTime; label: string }[] = [
    { id: 'any', label: 'هر ساعت' },
    { id: 'day', label: 'فقط روز' },
    { id: 'night', label: 'فقط شب' }
  ];
  const SPAWN_LIGHTS: { id: SpawnLight; label: string }[] = [
    { id: 'any', label: 'هر نور' },
    { id: 'bright', label: 'روشن (نور ۸+)' },
    { id: 'dark', label: 'تاریک (نور کمتر از ۸)' }
  ];

  let advancedOpen = $state(false);
  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let behaviorDraft = $state<MobBehavior>('neutral');
  let healthDraft = $state(20);
  let attackDraft = $state(2);
  let speedDraft = $state(0.25);
  let armorDraft = $state(0);
  let knockbackDraft = $state(0);
  let widthDraft = $state(0.6);
  let heightDraft = $state(1.8);
  let eyeDraft = $state(1.53);
  let ambientDraft = $state('');
  let hurtDraft = $state('');
  let deathDraft = $state('');
  let textureDraft = $state<string | null>(null);
  let modelDraft = $state<string | null>(null);
  let spawnGroupDraft = $state<SpawnGroup>('creature');
  let spawnWeightDraft = $state(10);
  let spawnMinDraft = $state(1);
  let spawnMaxDraft = $state(3);
  let spawnDimensionDraft = $state<SpawnDimension>('overworld');
  let spawnTimeDraft = $state<SpawnTime>('any');
  let spawnLightDraft = $state<SpawnLight>('any');
  let biomesDraft = $state('');
  let dropsDraft = $state<MobDrop[]>([]);
  let addDropId = $state('');
  let triggerDraft = $state<SentenceTrigger>('player_near');
  let actionDraft = $state<SentenceAction>('move_toward');
  let conditionDraft = $state<SentenceCondition>('none');
  let conditionValueDraft = $state(30);
  let itemDraft = $state('');
  let radiusDraft = $state(8);
  let cooldownDraft = $state(1);
  let tameItemDraft = $state('');
  let breedItemDraft = $state('');

  const mobs = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'mob' }> => n.kind === 'mob')
  );
  const mob = $derived.by<MobNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'mob') return sel;
    return mobs[0] ?? null;
  });
  const textures = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'texture' }> => n.kind === 'texture')
  );
  const models = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'model' }> => n.kind === 'model')
  );
  const dropCandidates = $derived.by(() => {
    const out: { id: string; label: string }[] = [];
    for (const n of app.sortedNodes()) {
      if (n.kind === 'item' || n.kind === 'block') {
        out.push({ id: n.id, label: `${n.nameFa || n.nameEn || n.id} — ${n.id}` });
      } else if (n.kind === 'armor_set') {
        for (const piece of ['helmet', 'chestplate', 'leggings', 'boots']) {
          const id = `${n.id}_${piece}`;
          out.push({ id, label: `${n.nameFa || n.nameEn || n.id} (${piece})` });
        }
      }
    }
    return out.sort((a, b) => a.id.localeCompare(b.id));
  });
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!mob || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === mob.uuid);
  });

  function syncFromMob(m: MobNode | null) {
    if (!m) return;
    untrack(() => {
      nameFaDraft = m.nameFa;
      nameEnDraft = m.nameEn;
      behaviorDraft = m.behavior;
      healthDraft = m.maxHealth;
      attackDraft = m.attackDamage;
      speedDraft = m.movementSpeed;
      armorDraft = m.armor;
      knockbackDraft = m.knockbackResistance;
      widthDraft = m.width;
      heightDraft = m.height;
      eyeDraft = m.eyeHeight;
      ambientDraft = m.ambientSound;
      hurtDraft = m.hurtSound;
      deathDraft = m.deathSound;
      textureDraft = m.textureRef;
      modelDraft = m.modelRef;
      spawnGroupDraft = m.spawn.group;
      spawnWeightDraft = m.spawn.weight;
      spawnMinDraft = m.spawn.minGroup;
      spawnMaxDraft = m.spawn.maxGroup;
      spawnDimensionDraft = m.spawn.dimension ?? 'overworld';
      spawnTimeDraft = m.spawn.time ?? 'any';
      spawnLightDraft = m.spawn.light ?? 'any';
      biomesDraft = m.spawn.biomes.join(', ');
      dropsDraft = m.drops.map((d) => ({ ...d }));
      tameItemDraft = m.tameItem ?? '';
      breedItemDraft = m.breedItem ?? '';
      if (!dropCandidates.some((c) => c.id === addDropId)) {
        addDropId = dropCandidates[0]?.id ?? '';
      }
    });
  }

  $effect(() => {
    const uuid = mob?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFromMob(mob);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function shortPath(id: string): string {
    const idx = id.indexOf(':');
    return idx >= 0 ? id.slice(idx + 1) : id;
  }

  function shortBiome(biome: string): string {
    const tag = biome.startsWith('#') ? '#' : '';
    const body = tag ? biome.slice(1) : biome;
    return tag + shortPath(body);
  }

  function errorsFor(field: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field === field && i.severity === 'error');
    const local = app.errorField;
    if (local && local.field === field && !out.some((i) => i.messageFa === local.message)) {
      out.push({
        code: 'command.mob',
        severity: 'error',
        nodeUuid: mob?.uuid ?? null,
        path: '',
        field,
        messageFa: local.message,
        technical: '',
        fix: null
      } as ValidationIssue);
    }
    return out;
  }

  async function setField(update: MobFieldUpdate) {
    if (!mob) return;
    await app.runCommand({ cmd: 'SetMobField', uuid: mob.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn', draft: string) {
    if (!mob) return;
    const v = draft.trim();
    const cur = field === 'nameFa' ? mob.nameFa : mob.nameEn;
    if (v !== cur) await setField({ field, value: v } as MobFieldUpdate);
  }

  async function commitNumber(
    field:
      | 'maxHealth'
      | 'attackDamage'
      | 'movementSpeed'
      | 'armor'
      | 'knockbackResistance'
      | 'width'
      | 'height'
      | 'eyeHeight',
    raw: string,
    draft: number
  ) {
    if (!mob) return;
    const v = Number(raw);
    if (!Number.isFinite(v)) return;
    const cur = {
      maxHealth: mob.maxHealth,
      attackDamage: mob.attackDamage,
      movementSpeed: mob.movementSpeed,
      armor: mob.armor,
      knockbackResistance: mob.knockbackResistance,
      width: mob.width,
      height: mob.height,
      eyeHeight: mob.eyeHeight
    }[field];
    if (v === cur) return;
    void draft;
    await setField({ field, value: v } as MobFieldUpdate);
  }

  async function commitBehavior(e: Event) {
    if (!mob) return;
    const v = (e.currentTarget as HTMLSelectElement).value as MobBehavior;
    behaviorDraft = v;
    if (v !== mob.behavior) await setField({ field: 'behavior', value: v });
  }

  async function commitSound(field: 'ambientSound' | 'hurtSound' | 'deathSound', value: string) {
    if (!mob) return;
    const v = value.trim();
    if (v !== mob[field]) await setField({ field, value: v } as MobFieldUpdate);
  }

  async function commitRef(field: 'textureRef' | 'modelRef', raw: string) {
    if (!mob) return;
    const v = raw ? raw : null;
    if (field === 'textureRef') textureDraft = v;
    else modelDraft = v;
    if (v !== mob[field]) await setField({ field, value: v });
  }

  async function commitSpawn(overrides: Partial<MobNode['spawn']> = {}) {
    if (!mob) return;
    const biomes = biomesDraft
      .split(/[,\n،]/)
      .map((b) => b.trim())
      .filter(Boolean);
    const next = {
      group: overrides.group ?? spawnGroupDraft,
      weight: overrides.weight ?? spawnWeightDraft,
      minGroup: overrides.minGroup ?? spawnMinDraft,
      maxGroup: overrides.maxGroup ?? spawnMaxDraft,
      dimension: overrides.dimension ?? spawnDimensionDraft,
      time: overrides.time ?? spawnTimeDraft,
      light: overrides.light ?? spawnLightDraft,
      biomes: overrides.biomes ?? biomes
    };
    await setField({ field: 'spawn', value: next });
  }

  async function commitSpawnNumber(which: 'weight' | 'minGroup' | 'maxGroup', raw: string) {
    if (!mob) return;
    const v = Number(raw);
    if (!Number.isFinite(v)) return;
    const val = Math.round(v);
    if (which === 'weight') spawnWeightDraft = val;
    else if (which === 'minGroup') spawnMinDraft = val;
    else spawnMaxDraft = val;
    if (val === mob.spawn[which]) return;
    await commitSpawn({ [which]: val });
  }

  async function commitDrops(next: MobDrop[]) {
    if (!mob) return;
    dropsDraft = next.map((d) => ({ ...d }));
    await setField({ field: 'drops', value: next });
  }

  function updateDrop(index: number, patch: Partial<MobDrop>) {
    if (!mob) return;
    const next = dropsDraft.map((d, i) => (i === index ? { ...d, ...patch } : d));
    void commitDrops(next);
  }

  const spawnPreview = $derived(app.snapshot?.spawnPreview ?? { rows: [], explanationFa: '', totalEntries: 0, activeEntries: 0 });
  const currentSpawnRow = $derived(spawnPreview.rows.find((r) => r.mobUuid === mob?.uuid) ?? null);

  const allowedActions = $derived(ALLOWED[triggerDraft] ?? []);
  const sentenceError = $derived(
    app.errorField && /^sentences|^mobUuid$|^index$|^from$|^to$/.test(app.errorField.field ?? '')
      ? app.errorField
      : null
  );

  function changeTrigger(e: Event) {
    triggerDraft = (e.currentTarget as HTMLSelectElement).value as SentenceTrigger;
    const allowed = ALLOWED[triggerDraft] ?? [];
    if (!allowed.includes(actionDraft)) actionDraft = allowed[0] ?? 'attack';
  }

  async function addSentence() {
    if (!mob) return;
    await app.runCommand({
      cmd: 'AddBehaviorSentence',
      mobUuid: mob.uuid,
      trigger: triggerDraft,
      action: actionDraft,
      condition: conditionDraft,
      conditionValue: conditionValueDraft,
      item: itemDraft.trim() || null,
      radius: radiusDraft,
      cooldownSecs: cooldownDraft
    });
  }

  async function reorderSentence(from: number, to: number) {
    if (!mob || to < 0 || to >= (mob.sentences?.length ?? 0)) return;
    await app.runCommand({ cmd: 'ReorderBehavior', mobUuid: mob.uuid, from, to });
  }

  async function removeSentence(index: number) {
    if (!mob) return;
    await app.runCommand({ cmd: 'RemoveBehaviorSentence', mobUuid: mob.uuid, index });
  }

  async function setPreset(kind: 'tame' | 'breed' | 'ride', enabled: boolean) {
    if (!mob) return;
    const item =
      kind === 'tame' ? tameItemDraft.trim() || null : kind === 'breed' ? breedItemDraft.trim() || null : null;
    await app.runCommand({ cmd: 'SetMobPreset', uuid: mob.uuid, preset: kind, enabled, item });
  }

  function sentenceLabel(trigger: SentenceTrigger, action: SentenceAction): string {
    return `${TRIGGERS.find((t) => t.id === trigger)?.label ?? trigger} ← ${ACTIONS.find((a) => a.id === action)?.label ?? action}`;
  }

  function conditionLabel(condition: SentenceCondition): string {
    return CONDITIONS.find((c) => c.id === condition)?.label ?? condition;
  }

  function addDrop() {
    if (!mob || !addDropId) return;
    const next = [...dropsDraft, { item: addDropId, min: 1, max: 1, chance: 1 }];
    void commitDrops(next);
  }

  function removeDrop(index: number) {
    if (!mob) return;
    void commitDrops(dropsDraft.filter((_, i) => i !== index));
  }

  async function removeMob() {
    if (!mob) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: mob.uuid });
    if (outcome) {
      app.notify('info', 'موجود حذف شد؛ با Ctrl+Z برمی‌گرده.');
      app.open('objects');
    }
  }
</script>

{#if !mob}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="mob" size={38} /></div>
      <h3>هنوز موجودی نساختی</h3>
      <p>از توی «شیءها» دکمهٔ «موجود» رو بزن تا با یه کلیک موجود تازه با تخم اسپاون ساخته بشه.</p>
      <button class="btn primary" onclick={() => app.open('objects')}>
        <Icon name="cube" size={14} /> رفتن به شیءها
      </button>
    </div>
  </div>
{:else}
  <div class="mob-panel" data-testid="mob-section">
    <header class="mob-head">
      <div class="row">
        <span class="m-ico"><Icon name="mob" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ موجود {mob.nameFa || mob.nameEn}</h3>
          <div class="ltr mono faint tiny">{mob.id} · {mob.id.split(':')[1] ?? mob.id}_spawn_egg</div>
        </div>
        <button class="icon-btn danger" onclick={removeMob} aria-label="حذف موجود" title="حذف موجود" data-testid="mob-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="mob-pills">
        <span class="pill accent">جان {fa(healthDraft)}</span>
        <span class="pill">حمله {fa(attackDraft)}</span>
        <span class="pill">عرض {fa(widthDraft)} · ارتفاع {fa(heightDraft)}</span>
        <span class="pill">تخم اسپاون {mob.id.split(':')[1] ?? mob.id}_spawn_egg</span>
      </div>
    </header>

    <section class="card">
      <div class="section-title">مشخصات اصلی</div>
      <span class="hint">اسم فارسی و انگلیسی توی بازی نشون داده می‌شن؛ رفتار مشخص می‌کنه به بازیکن حمله کنه یا نه.</span>
      <div class="two-col">
        <div class="field">
          <label for="mob-name-fa">اسم فارسی موجود</label>
          <input
            id="mob-name-fa"
            class="input"
            bind:value={nameFaDraft}
            onchange={() => commitText('nameFa', nameFaDraft)}
            data-testid="mob-name-fa"
          />
          {#each errorsFor('nameFa') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="mob-error-nameFa"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="mob-name-en">اسم انگلیسی موجود</label>
          <input
            id="mob-name-en"
            class="input ltr"
            bind:value={nameEnDraft}
            onchange={() => commitText('nameEn', nameEnDraft)}
            data-testid="mob-name-en"
          />
        </div>
      </div>

      <div class="two-col">
        <div class="field">
          <label for="mob-behavior">رفتار موجود</label>
          <select id="mob-behavior" class="select" value={behaviorDraft} onchange={commitBehavior} data-testid="mob-behavior">
            {#each BEHAVIORS as b (b.id)}
              <option value={b.id}>{b.label}</option>
            {/each}
          </select>
          <span class="hint">{BEHAVIORS.find((b) => b.id === behaviorDraft)?.hint}</span>
        </div>
        <div class="field">
          <label for="mob-health">جان (سلامتی)</label>
          <input
            id="mob-health"
            class="input"
            type="number"
            step="0.5"
            bind:value={healthDraft}
            onchange={(e) => commitNumber('maxHealth', (e.currentTarget as HTMLInputElement).value, healthDraft)}
            data-testid="mob-health"
            data-field="maxHealth"
          />
          <span class="hint">بین ۱ تا ۲۰۴۸؛ زامبی ۲۰ و باس معمولاً بیشتره.</span>
          {#each errorsFor('maxHealth') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="mob-error-maxHealth"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>

      <button
        class="more-toggle"
        onclick={() => (advancedOpen = !advancedOpen)}
        aria-expanded={advancedOpen}
        data-testid="mob-advanced"
      >
        <Icon name="chevron" size={13} /> تنظیمات بیشتر (حمله، زره، هیت‌باکس و صداها)
      </button>
      {#if advancedOpen}
        <div class="advanced-box" data-testid="mob-advanced-box">
          <div class="three-col">
            <div class="field">
              <label for="mob-attack">قدرت حمله</label>
              <input
                id="mob-attack"
                class="input"
                type="number"
                step="0.5"
                bind:value={attackDraft}
                onchange={(e) => commitNumber('attackDamage', (e.currentTarget as HTMLInputElement).value, attackDraft)}
                data-testid="mob-attack"
                data-field="attackDamage"
              />
              <span class="hint">بین ۰ تا ۲۰۴۸.</span>
              {#each errorsFor('attackDamage') as e (e.code + e.messageFa)}
                <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
              {/each}
            </div>
            <div class="field">
              <label for="mob-speed">سرعت راه رفتن</label>
              <input
                id="mob-speed"
                class="input"
                type="number"
                step="0.01"
                bind:value={speedDraft}
                onchange={(e) => commitNumber('movementSpeed', (e.currentTarget as HTMLInputElement).value, speedDraft)}
                data-testid="mob-speed"
                data-field="movementSpeed"
              />
              <span class="hint">بین ۰ تا ۵؛ معمولی حدود ۰٫۲۵.</span>
              {#each errorsFor('movementSpeed') as e (e.code + e.messageFa)}
                <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
              {/each}
            </div>
            <div class="field">
              <label for="mob-armor">زره</label>
              <input
                id="mob-armor"
                class="input"
                type="number"
                step="0.5"
                bind:value={armorDraft}
                onchange={(e) => commitNumber('armor', (e.currentTarget as HTMLInputElement).value, armorDraft)}
                data-testid="mob-armor"
                data-field="armor"
              />
              <span class="hint">بین ۰ تا ۱۰۰.</span>
              {#each errorsFor('armor') as e (e.code + e.messageFa)}
                <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
              {/each}
            </div>
          </div>
          <div class="three-col">
            <div class="field">
              <label for="mob-knockback">مقاومت به پرتاب</label>
              <input
                id="mob-knockback"
                class="input"
                type="number"
                step="0.05"
                min="0"
                max="1"
                bind:value={knockbackDraft}
                onchange={(e) => commitNumber('knockbackResistance', (e.currentTarget as HTMLInputElement).value, knockbackDraft)}
                data-testid="mob-knockback"
                data-field="knockbackResistance"
              />
              <span class="hint">بین ۰ تا ۱ (۰٪ تا ۱۰۰٪).</span>
              {#each errorsFor('knockbackResistance') as e (e.code + e.messageFa)}
                <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
              {/each}
            </div>
            <div class="field">
              <label for="mob-width">عرض هیت‌باکس</label>
              <input
                id="mob-width"
                class="input"
                type="number"
                step="0.1"
                bind:value={widthDraft}
                onchange={(e) => commitNumber('width', (e.currentTarget as HTMLInputElement).value, widthDraft)}
                data-testid="mob-width"
                data-field="width"
              />
              <span class="hint">بین ۰٫۱ تا ۸ بلوک.</span>
              {#each errorsFor('width') as e (e.code + e.messageFa)}
                <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
              {/each}
            </div>
            <div class="field">
              <label for="mob-height">ارتفاع هیت‌باکس</label>
              <input
                id="mob-height"
                class="input"
                type="number"
                step="0.1"
                bind:value={heightDraft}
                onchange={(e) => commitNumber('height', (e.currentTarget as HTMLInputElement).value, heightDraft)}
                data-testid="mob-height"
                data-field="height"
              />
              <span class="hint">بین ۰٫۱ تا ۸ بلوک.</span>
              {#each errorsFor('height') as e (e.code + e.messageFa)}
                <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
              {/each}
            </div>
          </div>
          <div class="two-col">
            <div class="field">
              <label for="mob-eye-height">ارتفاع چشم</label>
              <input
                id="mob-eye-height"
                class="input"
                type="number"
                step="0.05"
                bind:value={eyeDraft}
                onchange={(e) => commitNumber('eyeHeight', (e.currentTarget as HTMLInputElement).value, eyeDraft)}
                data-testid="mob-eye-height"
                data-field="eyeHeight"
              />
              <span class="hint">باید بیشتر از ۰ و کمتر یا مساوی ارتفاع بدن باشه؛ دوربین موجود این‌جاست.</span>
              {#each errorsFor('eyeHeight') as e (e.code + e.messageFa)}
                <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
              {/each}
            </div>
            <div class="field">
              <label for="mob-texture">بافت موجود</label>
              <select
                id="mob-texture"
                class="select"
                value={textureDraft ?? ''}
                onchange={(e) => commitRef('textureRef', (e.currentTarget as HTMLSelectElement).value)}
                data-testid="mob-texture"
              >
                <option value="">بافت خودکار (ساده)</option>
                {#each textures as t (t.uuid)}
                  <option value={t.uuid}>{t.id}</option>
                {/each}
              </select>
              <span class="hint">بافت انتخابی مستقیم توی رندرر موجود استفاده می‌شه.</span>
            </div>
          </div>
          <div class="field">
            <label for="mob-model">مدل موجود</label>
            <select
              id="mob-model"
              class="select"
              value={modelDraft ?? ''}
              onchange={(e) => commitRef('modelRef', (e.currentTarget as HTMLSelectElement).value)}
              data-testid="mob-model"
            >
              <option value="">مدل پیش‌فرض</option>
              {#each models as m (m.uuid)}
                <option value={m.uuid}>{m.nameFa || m.nameEn || m.id}</option>
              {/each}
            </select>
            <span class="hint">مدل جعبه‌ای هم می‌تونی به موجود وصل کنی؛ اگه مدل وصل باشه توی پیش‌نمایش با تکون ایستا دیده می‌شه.</span>
            {#if mob.modelRef}
              <button
                class="btn small"
                onclick={() => app.open('model')}
                data-testid="mob-open-model"
              >
                <Icon name="model" size={13} /> ویرایش مدل و استخوان‌های موجود
              </button>
            {/if}
          </div>
          <div class="three-col">
            <div class="field">
              <label for="mob-ambientSound">صدای محیطی</label>
              <input
                id="mob-ambientSound"
                class="input ltr"
                bind:value={ambientDraft}
                onchange={(e) => commitSound('ambientSound', (e.currentTarget as HTMLInputElement).value)}
                data-testid="mob-ambientSound"
                data-field="ambientSound"
              />
              {#each errorsFor('ambientSound') as e (e.code + e.messageFa)}
                <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
              {/each}
            </div>
            <div class="field">
              <label for="mob-hurtSound">صدای آسیب</label>
              <input
                id="mob-hurtSound"
                class="input ltr"
                bind:value={hurtDraft}
                onchange={(e) => commitSound('hurtSound', (e.currentTarget as HTMLInputElement).value)}
                data-testid="mob-hurtSound"
                data-field="hurtSound"
              />
              {#each errorsFor('hurtSound') as e (e.code + e.messageFa)}
                <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
              {/each}
            </div>
            <div class="field">
              <label for="mob-deathSound">صدای مرگ</label>
              <input
                id="mob-deathSound"
                class="input ltr"
                bind:value={deathDraft}
                onchange={(e) => commitSound('deathSound', (e.currentTarget as HTMLInputElement).value)}
                data-testid="mob-deathSound"
                data-field="deathSound"
              />
              {#each errorsFor('deathSound') as e (e.code + e.messageFa)}
                <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
              {/each}
            </div>
          </div>
        </div>
      {/if}
    </section>

    <section class="card" data-testid="mob-spawn-section">
      <div class="section-title">اسپاون توی دنیا</div>
      <span class="hint">اینا می‌گن موجود کجا و چقدر پیداش می‌شه؛ اسپاون با تخم همیشه کار می‌کنه.</span>
      <div class="three-col">
        <div class="field">
          <label for="mob-spawn-group">گروه اسپاون</label>
          <select
            id="mob-spawn-group"
            class="select"
            value={spawnGroupDraft}
            onchange={(e) => {
              spawnGroupDraft = (e.currentTarget as HTMLSelectElement).value as SpawnGroup;
              void commitSpawn({ group: spawnGroupDraft });
            }}
            data-testid="mob-spawn-group"
          >
            {#each SPAWN_GROUPS as g (g.id)}
              <option value={g.id}>{g.label}</option>
            {/each}
          </select>
        </div>
        <div class="field">
          <label for="mob-spawn-weight">وزن اسپاون</label>
          <input
            id="mob-spawn-weight"
            class="input"
            type="number"
            bind:value={spawnWeightDraft}
            onchange={(e) => commitSpawnNumber('weight', (e.currentTarget as HTMLInputElement).value)}
            data-testid="mob-spawn-weight"
            data-field="spawn.weight"
          />
          <span class="hint">۱ تا ۱۰۰۰؛ عدد بیشتر یعنی شانس بیشتر.</span>
          {#if currentSpawnRow}
            <span class="hint weight-explain" data-testid="mob-weight-chance">
              وزن یعنی شانس نسبی: بین موجودهای «{currentSpawnRow.groupLabelFa}» توی «{currentSpawnRow.dimensionLabelFa}» سهم این موجود حدود
              {fa(currentSpawnRow.relativePercent)}٪ ـه (وزن {fa(currentSpawnRow.weight)} از {fa(currentSpawnRow.bucketWeight)}). وزن بیشتر یعنی بیشتر پیداش می‌شه، نه تعداد.
            </span>
          {/if}
          {#each errorsFor('spawn.weight') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="mob-spawn-min">حداقل گروه / حداکثر گروه</label>
          <div class="pair">
            <input
              id="mob-spawn-min"
              class="input"
              type="number"
              bind:value={spawnMinDraft}
              onchange={(e) => commitSpawnNumber('minGroup', (e.currentTarget as HTMLInputElement).value)}
              data-testid="mob-spawn-min"
              data-field="spawn.minGroup"
            />
            <input
              class="input"
              type="number"
              aria-label="حداکثر گروه"
              bind:value={spawnMaxDraft}
              onchange={(e) => commitSpawnNumber('maxGroup', (e.currentTarget as HTMLInputElement).value)}
              data-testid="mob-spawn-max"
              data-field="spawn.maxGroup"
            />
          </div>
          <span class="hint">۱ تا ۶۴ و حداکثر نباید از حداقل کمتر باشه.</span>
          {#each errorsFor('spawn.minGroup') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
          {#each errorsFor('spawn.maxGroup') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="three-col">
        <div class="field">
          <label for="mob-spawn-dimension">بُعد اسپاون</label>
          <select
            id="mob-spawn-dimension"
            class="select"
            value={spawnDimensionDraft}
            onchange={(e) => {
              spawnDimensionDraft = (e.currentTarget as HTMLSelectElement).value as SpawnDimension;
              void commitSpawn({ dimension: spawnDimensionDraft });
            }}
            data-testid="mob-spawn-dimension"
          >
            {#each SPAWN_DIMENSIONS as d (d.id)}
              <option value={d.id}>{d.label}</option>
            {/each}
          </select>
          <span class="hint">پیش‌فرض فقط توی همین بُعد اسپاون می‌شه.</span>
        </div>
        <div class="field">
          <label for="mob-spawn-time">ساعت اسپاون</label>
          <select
            id="mob-spawn-time"
            class="select"
            value={spawnTimeDraft}
            onchange={(e) => {
              spawnTimeDraft = (e.currentTarget as HTMLSelectElement).value as SpawnTime;
              void commitSpawn({ time: spawnTimeDraft });
            }}
            data-testid="mob-spawn-time"
          >
            {#each SPAWN_TIMES as t (t.id)}
              <option value={t.id}>{t.label}</option>
            {/each}
          </select>
        </div>
        <div class="field">
          <label for="mob-spawn-light">نور اسپاون</label>
          <select
            id="mob-spawn-light"
            class="select"
            value={spawnLightDraft}
            onchange={(e) => {
              spawnLightDraft = (e.currentTarget as HTMLSelectElement).value as SpawnLight;
              void commitSpawn({ light: spawnLightDraft });
            }}
            data-testid="mob-spawn-light"
          >
            {#each SPAWN_LIGHTS as l (l.id)}
              <option value={l.id}>{l.label}</option>
            {/each}
          </select>
        </div>
      </div>
      <div class="field">
        <label for="mob-spawn-biomes">بایوم‌های اسپاون <span class="faint">(با ویرگول جدا کن)</span></label>
        <input
          id="mob-spawn-biomes"
          class="input ltr"
          bind:value={biomesDraft}
          onchange={() => commitSpawn()}
          data-testid="mob-spawn-biomes"
          data-field="spawn.biomes"
        />
        <span class="hint">مثل minecraft:plains, minecraft:the_nether یا #minecraft:is_forest؛ بایوم بُعد دیگه پیش‌فرض نادیده گرفته می‌شه.</span>
        {#each issues.filter((i) => i.field === 'spawn.biomes' || i.field.startsWith('spawn.biomes[')) as e (e.code + e.field + e.messageFa)}
          <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid={`mob-spawn-biome-${e.severity}`}>
            <Icon name="warning" size={12} /> {e.messageFa}
          </div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="mob-spawn-table-section">
      <div class="section-title">جدول اسپاون پروژه</div>
      <span class="hint" data-testid="spawn-table-explanation">{spawnPreview.explanationFa}</span>
      <div class="spawn-table-wrap">
        <table class="spawn-table" data-testid="spawn-preview-table">
          <thead>
            <tr>
              <th>موجود و بایوم‌ها</th>
              <th>وزن و شانس</th>
              <th>بُعد، ساعت، نور</th>
              <th>تعداد و گروه</th>
            </tr>
          </thead>
          <tbody>
            {#each spawnPreview.rows as row (row.mobUuid)}
              <tr
                class:current={mob && row.mobUuid === mob.uuid}
                class:inactive={!row.active}
                data-testid={`spawn-row-${row.mobId}`}
                onclick={() => app.select(row.mobUuid, 'mobs')}
              >
                <td class="col-mob" title={row.mobId + ' · ' + row.effectiveBiomes.join(', ')}>
                  <strong>{row.nameFa}</strong>
                  <div class="ltr mono faint tiny id-line">{shortPath(row.mobId)}</div>
                  <div class="ltr tiny biome-line">{row.effectiveBiomes.map(shortBiome).join(', ')}</div>
                  {#if row.ignoredBiomes.length}
                    <div class="ltr tiny ignored-line">{row.ignoredBiomes.map(shortBiome).join(', ')} نادیده</div>
                  {/if}
                </td>
                <td class="col-weight">
                  <strong>{fa(row.weight)}</strong>
                  <div>{fa(row.relativePercent)}٪</div>
                  <div class="faint tiny">از {fa(row.bucketWeight)}</div>
                </td>
                <td class="col-dim">
                  <div>{row.dimensionLabelFa}</div>
                  <div class="faint tiny">{row.timeLabelFa}</div>
                  <div class="faint tiny">{row.lightLabelFa}</div>
                </td>
                <td class="col-group">
                  <div>{fa(row.minGroup)} تا {fa(row.maxGroup)}</div>
                  <div class="faint tiny">{row.groupLabelFa}</div>
                </td>
              </tr>
              {#if row.noteFa}
                <tr class="note-row">
                  <td colspan="4">{row.noteFa}</td>
                </tr>
              {/if}
            {/each}
          </tbody>
        </table>
      </div>
      <span class="hint" data-testid="spawn-table-summary">
        {fa(spawnPreview.activeEntries)} از {fa(spawnPreview.totalEntries)} موجود اسپاون طبیعی دارن؛ بقیه فقط با تخم یا دستور میان.
      </span>
    </section>

    <section class="card" data-testid="mob-behavior-section">
      <div class="section-title">جمله‌های رفتاری (اول این، بعد این)</div>
      <span class="hint">رفتار موجود رو با جمله‌های ساده بگو؛ هر جمله بالاتر توی لیست اولویت بیشتری داره و مستقیم به هدف بازی تبدیل می‌شه.</span>
      {#if (mob.sentences ?? []).length === 0}
        <div class="empty-members"><Icon name="info" size={13} /> هنوز جملهٔ رفتاری نداری؛ از پایین یکی اضافه کن.</div>
      {:else}
        <div class="sentence-list" data-testid="mob-sentence-list">
          {#each mob.sentences ?? [] as sentence, i (i)}
            <div class="sentence-row" data-testid={`mob-sentence-${i}`}>
              <span class="priority-badge">{i === 0 ? 'اول' : i === 1 ? 'بعد' : (i + 1).toLocaleString('fa-IR')}</span>
              <div class="sentence-text">
                <strong>{sentenceLabel(sentence.trigger, sentence.action)}</strong>
                <span class="faint tiny">
                  {conditionLabel(sentence.condition)}
                  {#if sentence.condition === 'health_below'} ({sentence.conditionValue.toLocaleString('fa-IR')}٪){/if}
                  {#if sentence.item} · {sentence.item}{/if}
                  {#if sentence.trigger === 'player_near'} · شعاع {sentence.radius.toLocaleString('fa-IR')}{/if}
                  {#if sentence.cooldownSecs > 0} · هر بار {sentence.cooldownSecs.toLocaleString('fa-IR')} ثانیه صبر{/if}
                </span>
              </div>
              <button class="icon-btn small" onclick={() => reorderSentence(i, i - 1)} disabled={i === 0} aria-label="بالاتر" data-testid={`mob-sentence-up-${i}`}>
                <Icon name="chevron" size={12} />
              </button>
              <button class="icon-btn small" onclick={() => reorderSentence(i, i + 1)} disabled={i === (mob.sentences?.length ?? 0) - 1} aria-label="پایین‌تر" data-testid={`mob-sentence-down-${i}`}>
                <Icon name="chevron" size={12} />
              </button>
              <button class="icon-btn danger small" onclick={() => removeSentence(i)} aria-label="حذف جمله" data-testid={`mob-sentence-remove-${i}`}>
                <Icon name="close" size={12} />
              </button>
            </div>
          {/each}
        </div>
        <div class="hint" data-testid="mob-sentence-order">
          ترتیب اولویت: {(mob.sentences ?? []).map((s, i) => `${(i + 1).toLocaleString('fa-IR')}. ${ACTIONS.find((a) => a.id === s.action)?.label ?? s.action}`).join(' ← ')}
        </div>
      {/if}
      {#each issues.filter((i) => i.field?.startsWith('sentences') && i.severity === 'error') as e (e.code + e.field + e.messageFa)}
        <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
      {#if sentenceError}
        <div class="field-error" data-testid="mob-sentence-error"><Icon name="warning" size={12} /> {sentenceError.message}</div>
      {/if}
      <div class="sentence-builder">
        <div class="two-col">
          <div class="field">
            <label for="mob-sentence-trigger">کِی اتفاق بیفته؟</label>
            <select id="mob-sentence-trigger" class="select" value={triggerDraft} onchange={changeTrigger} data-testid="mob-sentence-trigger">
              {#each TRIGGERS as t (t.id)}
                <option value={t.id}>{t.label}</option>
              {/each}
            </select>
          </div>
          <div class="field">
            <label for="mob-sentence-action">چیکار کنه؟</label>
            <select id="mob-sentence-action" class="select" value={actionDraft} onchange={(e) => (actionDraft = (e.currentTarget as HTMLSelectElement).value as SentenceAction)} data-testid="mob-sentence-action">
              {#each allowedActions as a (a)}
                <option value={a}>{ACTIONS.find((x) => x.id === a)?.label ?? a}</option>
              {/each}
            </select>
            <span class="hint">فقط کارهایی که این حالت واقعاً پشتیبانی می‌کنه این‌جا میاد.</span>
          </div>
        </div>
        <div class="three-col">
          <div class="field">
            <label for="mob-sentence-condition">شرط اضافه</label>
            <select id="mob-sentence-condition" class="select" value={conditionDraft} onchange={(e) => (conditionDraft = (e.currentTarget as HTMLSelectElement).value as SentenceCondition)} data-testid="mob-sentence-condition">
              {#each CONDITIONS as c (c.id)}
                <option value={c.id}>{c.label}</option>
              {/each}
            </select>
          </div>
          <div class="field">
            <label for="mob-sentence-condition-value">درصد جان برای شرط</label>
            <input id="mob-sentence-condition-value" class="input" type="number" min="1" max="100" bind:value={conditionValueDraft} data-testid="mob-sentence-condition-value" />
          </div>
          <div class="field">
            <label for="mob-sentence-item">آیتم یا بلوک (اختیاری)</label>
            <input id="mob-sentence-item" class="input ltr" placeholder="firecraft:ember_shard" bind:value={itemDraft} data-testid="mob-sentence-item" />
          </div>
        </div>
        <div class="three-col">
          <div class="field">
            <label for="mob-sentence-radius">شعاع نزدیک‌شدن (بلوک)</label>
            <input id="mob-sentence-radius" class="input" type="number" min="1" max="32" bind:value={radiusDraft} data-testid="mob-sentence-radius" />
          </div>
          <div class="field">
            <label for="mob-sentence-cooldown">فاصلهٔ تکرار (ثانیه)</label>
            <input id="mob-sentence-cooldown" class="input" type="number" min="0" max="60" step="0.5" bind:value={cooldownDraft} data-testid="mob-sentence-cooldown" />
          </div>
          <div class="field end-field">
            <button class="btn small primary" onclick={addSentence} disabled={app.busy} data-testid="mob-sentence-add">
              <Icon name="plus" size={13} /> افزودن جمله
            </button>
          </div>
        </div>
      </div>

      <div class="section-title presets-title">پیش‌تنظیم‌های موجود</div>
      <span class="hint">رام‌شدن، تولیدمثل و سواری با یه تیک روشن می‌شن؛ آیتم لازم رو هم کنارش می‌نویسیم.</span>
      <div class="preset-grid">
        <div class="preset-card" data-testid="mob-preset-tame-card">
          <label class="check-line">
            <input type="checkbox" checked={mob.tameable} onchange={(e) => { tameItemDraft = tameItemDraft || mob.tameItem || 'firecraft:ember_shard'; void setPreset('tame', (e.currentTarget as HTMLInputElement).checked); }} data-testid="mob-preset-tame" />
            <span>رام‌شدنی</span>
          </label>
          <input class="input ltr" placeholder="آیتم رام‌کردن" value={tameItemDraft} oninput={(e) => (tameItemDraft = (e.currentTarget as HTMLInputElement).value)} onchange={() => mob.tameable && setPreset('tame', true)} data-testid="mob-preset-tame-item" />
        </div>
        <div class="preset-card" data-testid="mob-preset-breed-card">
          <label class="check-line">
            <input type="checkbox" checked={mob.breedable} onchange={(e) => { breedItemDraft = breedItemDraft || mob.breedItem || 'minecraft:wheat'; void setPreset('breed', (e.currentTarget as HTMLInputElement).checked); }} data-testid="mob-preset-breed" />
            <span>تولیدمثل</span>
          </label>
          <input class="input ltr" placeholder="آیتم غذا" value={breedItemDraft} oninput={(e) => (breedItemDraft = (e.currentTarget as HTMLInputElement).value)} onchange={() => mob.breedable && setPreset('breed', true)} data-testid="mob-preset-breed-item" />
        </div>
        <div class="preset-card" data-testid="mob-preset-ride-card">
          <label class="check-line">
            <input type="checkbox" checked={mob.rideable} onchange={(e) => setPreset('ride', (e.currentTarget as HTMLInputElement).checked)} data-testid="mob-preset-ride" />
            <span>قابل سواری</span>
          </label>
          <span class="hint tiny">بازیکن می‌تونه سوارش بشه و باهاش راه بره.</span>
        </div>
      </div>
    </section>

    <section class="card" data-testid="mob-drops-section">
      <div class="section-row">
        <div>
          <div class="section-title">دراپ‌ها (لوت)</div>
          <span class="hint">وقتی موجود شکست می‌خوره این آیتم‌ها با همین تعداد و شانس می‌ریزن.</span>
        </div>
      </div>
      {#if dropsDraft.length === 0}
        <div class="empty-members"><Icon name="info" size={13} /> هنوز چیزی دراپ نمی‌کنه؛ از پایین آیتم اضافه کن.</div>
      {:else}
        <div class="drop-list">
          {#each dropsDraft as drop, index (index)}
            <div class="drop-row" data-testid={`mob-drop-${index}`}>
              <select
                class="select"
                value={drop.item}
                onchange={(e) => updateDrop(index, { item: (e.currentTarget as HTMLSelectElement).value })}
                data-testid={`mob-drop-item-${index}`}
                aria-label="آیتم دراپ"
              >
                {#if !dropCandidates.some((c) => c.id === drop.item)}
                  <option value={drop.item}>{drop.item}</option>
                {/if}
                {#each dropCandidates as c (c.id)}
                  <option value={c.id}>{c.label}</option>
                {/each}
              </select>
              <div class="drop-nums">
                <label>
                  <span class="faint tiny">کم</span>
                  <input
                    class="input"
                    type="number"
                    min="1"
                    value={drop.min}
                    onchange={(e) => updateDrop(index, { min: Math.round(Number((e.currentTarget as HTMLInputElement).value)) })}
                    data-testid={`mob-drop-min-${index}`}
                  />
                </label>
                <label>
                  <span class="faint tiny">زیاد</span>
                  <input
                    class="input"
                    type="number"
                    min="1"
                    value={drop.max}
                    onchange={(e) => updateDrop(index, { max: Math.round(Number((e.currentTarget as HTMLInputElement).value)) })}
                    data-testid={`mob-drop-max-${index}`}
                  />
                </label>
                <label>
                  <span class="faint tiny">شانس ٪</span>
                  <input
                    class="input"
                    type="number"
                    min="0"
                    max="100"
                    value={Math.round(drop.chance * 100)}
                    onchange={(e) => updateDrop(index, { chance: Number((e.currentTarget as HTMLInputElement).value) / 100 })}
                    data-testid={`mob-drop-chance-${index}`}
                  />
                </label>
              </div>
              <button class="icon-btn danger small" onclick={() => removeDrop(index)} aria-label="برداشتن دراپ" data-testid={`mob-drop-remove-${index}`}>
                <Icon name="close" size={12} />
              </button>
            </div>
          {/each}
        </div>
      {/if}
      <div class="row wrap add-drop-row">
        <select class="select grow" bind:value={addDropId} data-testid="mob-drop-add-item" aria-label="آیتم تازه برای دراپ">
          {#each dropCandidates as c (c.id)}
            <option value={c.id}>{c.label}</option>
          {/each}
        </select>
        <button class="btn small primary" onclick={addDrop} disabled={app.busy} data-testid="mob-drop-add">
          <Icon name="plus" size={13} /> افزودن دراپ
        </button>
      </div>
    </section>
  </div>
{/if}

<style>
  .mob-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-bottom: 10px;
  }
  .mob-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 180, 84, 0.25);
    background: linear-gradient(180deg, rgba(255, 180, 84, 0.09), rgba(255, 180, 84, 0.02));
  }
  .m-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    color: var(--accent);
    background: var(--accent-soft);
    border: 1px solid rgba(255, 180, 84, 0.3);
    flex: 0 0 auto;
  }
  .mob-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .mob-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.35);
  }
  .two-col {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .three-col {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }
  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 5px;
  }
  .more-toggle {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 7px 10px;
    border-radius: 9px;
    border: 1px dashed var(--border-strong);
    background: rgba(255, 255, 255, 0.02);
    color: var(--text);
    font-size: 11.5px;
  }
  .more-toggle:hover {
    border-color: rgba(255, 180, 84, 0.5);
    background: var(--accent-soft);
  }
  .advanced-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 9px;
    border-radius: 10px;
    border: 1px solid rgba(255, 180, 84, 0.22);
    background: rgba(255, 180, 84, 0.04);
  }
  .empty-members {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px;
    border-radius: 9px;
    border: 1px dashed var(--border);
    color: var(--muted);
    font-size: 11px;
  }
  .drop-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .drop-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: 6px;
    align-items: center;
    padding: 7px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.4);
  }
  .drop-nums {
    display: flex;
    gap: 4px;
  }
  .drop-nums label {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 48px;
  }
  .drop-nums .input {
    padding: 4px 6px;
    text-align: center;
  }
  .add-drop-row {
    align-items: stretch;
  }
  .danger {
    color: #ff8f8f;
  }
  @media (max-width: 1100px) {
    .three-col {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .drop-row {
      grid-template-columns: minmax(0, 1fr) auto;
    }
    .drop-nums {
      grid-column: 1 / -1;
    }
  }

  .sentence-list {
    display: grid;
    gap: 8px;
    margin: 10px 0;
  }
  .sentence-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: rgba(10, 16, 26, 0.45);
  }
  .priority-badge {
    min-width: 34px;
    text-align: center;
    padding: 3px 6px;
    border-radius: 999px;
    background: rgba(255, 180, 84, 0.18);
    color: var(--accent);
    font-size: 11px;
    font-weight: 700;
  }
  .sentence-text {
    display: grid;
    flex: 1;
    gap: 2px;
  }
  .sentence-builder {
    margin-top: 10px;
    padding: 10px;
    border: 1px dashed var(--line);
    border-radius: 14px;
  }
  .end-field {
    align-self: end;
  }
  .presets-title {
    margin-top: 16px;
  }
  .preset-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
    margin-top: 8px;
  }
  .preset-card {
    display: grid;
    gap: 6px;
    padding: 8px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: rgba(10, 16, 26, 0.35);
  }
  .check-line {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    font-weight: 600;
  }
  .field-warning {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    color: #ffd38a;
    font-size: 11px;
    line-height: 1.6;
  }
  .weight-explain {
    color: #ffe1b3;
    line-height: 1.7;
  }
  .spawn-table-wrap {
    width: 100%;
    max-width: 100%;
    overflow-x: hidden;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: rgba(5, 9, 15, 0.4);
  }
  .spawn-table {
    width: 100%;
    table-layout: fixed;
    border-collapse: collapse;
    font-size: 10.5px;
  }
  .spawn-table th,
  .spawn-table td {
    padding: 6px 6px;
    text-align: right;
    border-bottom: 1px solid var(--border);
    white-space: normal;
    overflow-wrap: anywhere;
    vertical-align: top;
    line-height: 1.55;
  }
  .spawn-table th {
    color: var(--muted);
    font-weight: 600;
    background: rgba(255, 180, 84, 0.06);
  }
  .spawn-table .col-mob {
    width: 35%;
  }
  .spawn-table .col-weight {
    width: 15%;
  }
  .spawn-table .col-dim {
    width: 27%;
  }
  .spawn-table .col-group {
    width: 23%;
  }
  .spawn-table .id-line,
  .spawn-table .biome-line,
  .spawn-table .ignored-line {
    font-size: 9.5px;
    line-height: 1.5;
    margin-top: 2px;
    overflow-wrap: break-word;
  }
  .spawn-table .id-line {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .spawn-table .ignored-line {
    color: #ffd38a;
  }
  .spawn-table tbody tr {
    cursor: pointer;
  }
  .spawn-table tbody tr.current {
    background: rgba(255, 180, 84, 0.1);
  }
  .spawn-table tbody tr.inactive {
    opacity: 0.6;
  }
  .spawn-table tr.note-row td {
    white-space: normal;
    color: #ffd38a;
    font-size: 10.5px;
    line-height: 1.6;
    background: rgba(255, 180, 84, 0.04);
  }
</style>
