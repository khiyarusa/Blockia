<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    DisplayTransform,
    ModelBone,
    ModelElement,
    ModelFieldUpdate,
    ModelAnimation,
    ModelNode,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  const PRESETS = [
    { id: 'minecraft:block/cube_all', label: 'مکعب', hint: 'مدل مکعبی کامل برای بلوک' },
    { id: 'minecraft:block/cross', label: 'گل و بوته', hint: 'دو صفحهٔ ضربدری برای گیاه' },
    { id: 'minecraft:item/handheld', label: 'دسته‌ای', hint: 'برای ابزار و سلاح توی دست' },
    { id: 'minecraft:block/glass_pane_post', label: 'شیشه/پنل', hint: 'مدل باریک شبیه شیشه' }
  ];
  const FACES = [
    { id: 'north', label: 'شمال' },
    { id: 'east', label: 'شرق' },
    { id: 'south', label: 'جنوب' },
    { id: 'west', label: 'غرب' },
    { id: 'up', label: 'بالا' },
    { id: 'down', label: 'پایین' }
  ];
  const DISPLAY_TARGETS = [
    { id: 'gui', label: 'توی کیف' },
    { id: 'hand', label: 'توی دست' },
    { id: 'ground', label: 'روی زمین' }
  ];

  let selectedElement = $state(0);
  let activeFace = $state('north');
  let activeDisplay = $state<'gui' | 'hand' | 'ground'>('gui');
  let importBusy = $state(false);
  let importError = $state<string | null>(null);

  const ENTITY_CLIPS = [
    { id: 'walk', label: 'راه رفتن' },
    { id: 'idle', label: 'ایستاده' },
    { id: 'attack', label: 'حمله' },
    { id: 'hurt', label: 'آسیب' },
    { id: 'death', label: 'مرگ' }
  ];

  const model = $derived.by<ModelNode | null>(() => {
    if (!app.snapshot) return null;
    const selected = app.selectedNode();
    if (selected && selected.kind === 'model') return selected;
    return (
      Object.values(app.snapshot.project.nodes).find(
        (n): n is Extract<Node, { kind: 'model' }> => n.kind === 'model'
      ) ?? null
    );
  });

  const animations = $derived<ModelAnimation[]>(model?.animations ?? []);
  const activeClip = $derived(animations.find((a) => a.name === app.animationClip) ?? animations[0] ?? null);
  const activeClipName = $derived(activeClip?.name ?? '');
  const timelineError = $derived(
    app.errorField && /^(time|rotation|clip|bone|name|length|index)$/.test(app.errorField.field ?? '')
      ? app.errorField
      : null
  );

  const textures = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'texture' }> => n.kind === 'texture')
  );

  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!model || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === model.uuid);
  });

  $effect(() => {
    const uuid = model?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    if (model && selectedElement >= model.elements.length) selectedElement = 0;
  });

  const element = $derived(model ? (model.elements[selectedElement] ?? model.elements[0] ?? null) : null);
  const activeUv = $derived(element ? (element.faces[activeFace] ?? [0, 0, 4, 4]) : [0, 0, 4, 4]);
  const tex = $derived(model?.textureRef ? app.snapshot?.project.nodes[model.textureRef] ?? null : null);
  const texNode = $derived(tex && tex.kind === 'texture' ? tex : null);
  const currentTransform = $derived<DisplayTransform | null>(
    model ? model.display[activeDisplay] : null
  );
  const isEntity = $derived(Boolean(model && (model.entity || (model.bones?.length ?? 0) > 0)));
  const atlasW = $derived(
    model?.resolution?.[0] ??
      (model?.entity ? Math.max(16, texNode?.size ?? 16) : Math.max(16, texNode?.size ?? 16))
  );
  const atlasH = $derived(
    model?.resolution?.[1] ??
      (model?.entity ? Math.max(16, texNode?.size ?? 16) : Math.max(16, texNode?.size ?? 16))
  );
  const atlasDisplayW = 176;
  const atlasDisplayH = $derived(Math.max(40, Math.round((atlasDisplayW * atlasH) / Math.max(1, atlasW))));

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function fieldErrors(base: string): ValidationIssue[] {
    return issues.filter((i) => i.field === base && i.severity === 'error');
  }

  function errorsMatching(prefix: string): ValidationIssue[] {
    return issues.filter((i) => (i.field === prefix || i.field.startsWith(prefix + '[') || i.field.startsWith(prefix + '.')) && i.severity === 'error');
  }

  function warningsMatching(prefix: string): ValidationIssue[] {
    return issues.filter((i) => (i.field === prefix || i.field.startsWith(prefix + '.')) && i.severity === 'warning');
  }

  function localMessagesFor(prefix: string): string[] {
    const l = app.errorField;
    if (!l || !l.message) return [];
    const f = l.field ?? '';
    if (f === prefix || f.startsWith(prefix + '.') || f.startsWith(prefix + '[')) {
      return [l.message];
    }
    return [];
  }

  function localError(base: string): boolean {
    return Boolean(app.errorField && (app.errorField.field === base || app.errorField.field?.startsWith(base + '.')));
  }

  async function addAnimationClip() {
    if (!model) return;
    const existing = new Set((model.animations ?? []).map((a) => a.name));
    const next = ENTITY_CLIPS.find((c) => !existing.has(c.id));
    if (!next) return;
    await app.runCommand({
      cmd: 'AddAnimationClip',
      modelUuid: model.uuid,
      name: next.id,
      length: next.id === 'walk' ? 1 : 1.5,
      looped: next.id === 'walk' || next.id === 'idle'
    } as any);
    app.animationClip = next.id;
  }

  async function addKeyframe() {
    if (!model || !activeClip) return;
    const bone = (model.bones ?? [])[0]?.name ?? '';
    if (!bone) return;
    const nextTime = Math.min(
      activeClip.length,
      activeClip.tracks.length === 0 ? 0 : Math.round((activeClip.length / 3) * 100) / 100
    );
    await app.runCommand({
      cmd: 'AddKeyframe',
      modelUuid: model.uuid,
      clip: activeClipName,
      bone,
      time: nextTime,
      rotation: [0, 10, 0],
      position: [0, 0, 0],
      easing: 'ease_in_out'
    } as any);
  }

  async function moveKeyframe(trackIndex: number, kfIndex: number, patch: Record<string, unknown>) {
    if (!model || !activeClip) return;
    const track = activeClip.tracks[trackIndex];
    const kf = track?.keyframes[kfIndex];
    if (!track || !kf) return;
    await app.runCommand({
      cmd: 'MoveKeyframe',
      modelUuid: model.uuid,
      clip: activeClipName,
      bone: track.bone,
      index: kfIndex,
      time: (patch.time as number | undefined) ?? kf.time,
      rotation: (patch.rotation as [number, number, number] | undefined) ?? kf.rotation,
      easing: (patch.easing as string | undefined) ?? kf.easing
    } as any);
  }

  async function removeKeyframe(trackIndex: number, kfIndex: number) {
    if (!model || !activeClip) return;
    const track = activeClip.tracks[trackIndex];
    if (!track) return;
    await app.runCommand({
      cmd: 'RemoveKeyframe',
      modelUuid: model.uuid,
      clip: activeClipName,
      bone: track.bone,
      index: kfIndex
    } as any);
  }

  async function setField(update: ModelFieldUpdate) {
    if (!model) return;
    await app.runCommand({ cmd: 'SetModelField', uuid: model.uuid, update });
  }

  async function setParent(e: Event) {
    if (!model) return;
    const v = (e.currentTarget as HTMLSelectElement).value;
    if (v !== model.parent) await setField({ field: 'parent', value: v });
  }

  async function setTexture(e: Event) {
    if (!model) return;
    const raw = (e.currentTarget as HTMLSelectElement).value;
    const v = raw || null;
    if (v !== model.textureRef) await setField({ field: 'textureRef', value: v });
  }

  async function addElement() {
    if (!model) return;
    const outcome = await app.runCommand({
      cmd: 'AddModelElement',
      modelUuid: model.uuid,
      from: [0, 0, 0],
      to: [8, 8, 8],
      uv: [0, 0, 8, 8]
    });
    if (outcome && model.elements.length < 24) selectedElement = model.elements.length;
  }

  async function removeElement(index: number) {
    await setField({ field: 'removeElement', value: { index } });
    if (selectedElement >= index && selectedElement > 0) selectedElement -= 1;
  }

  function cloneElement(el: ModelElement): ModelElement {
    return JSON.parse(JSON.stringify(el)) as ModelElement;
  }

  async function patchElement(index: number, patch: (el: ModelElement) => void) {
    if (!model || !model.elements[index]) return;
    const next = cloneElement(model.elements[index]);
    patch(next);
    await setField({ field: 'setElement', value: { index, element: next } });
  }

  function readNum(e: Event, fallback: number): number {
    const n = Number((e.currentTarget as HTMLInputElement).value);
    return Number.isFinite(n) ? n : fallback;
  }

  async function setVec3(
    index: number,
    key: 'from' | 'to' | 'rotation' | 'origin',
    axis: number,
    e: Event
  ) {
    if (!model) return;
    const el = model.elements[index];
    if (!el) return;
    if (key === 'from' || key === 'to') {
      const base = el[key];
      const v = readNum(e, base[axis]);
      if (v === base[axis]) return;
      await patchElement(index, (draft) => {
        draft[key][axis] = v;
      });
      return;
    }
    if (key === 'origin') {
      const base = el.origin ?? [8, 8, 8];
      const v = readNum(e, base[axis]);
      if (el.origin && v === base[axis]) return;
      await patchElement(index, (draft) => {
        const next: [number, number, number] = [...(draft.origin ?? [8, 8, 8])] as [number, number, number];
        next[axis] = v;
        draft.origin = next;
      });
      return;
    }
    // rotation: all zero means no rotation
    const base = el.rotation ?? [0, 0, 0];
    const v = readNum(e, base[axis]);
    if (v === base[axis]) return;
    const next: [number, number, number] = [...base] as [number, number, number];
    next[axis] = v;
    await patchElement(index, (draft) => {
      if (Math.abs(next[0]) < 0.001 && Math.abs(next[1]) < 0.001 && Math.abs(next[2]) < 0.001) {
        draft.rotation = null;
      } else {
        draft.rotation = next;
        if (!draft.origin) draft.origin = [8, 8, 8];
      }
    });
  }

  async function setUv(axis: number, e: Event) {
    if (!model || !element) return;
    const current = element.faces[activeFace] ?? [0, 0, 4, 4];
    const v = readNum(e, current[axis]);
    if (v === current[axis]) return;
    const next: [number, number, number, number] = [...current] as [number, number, number, number];
    next[axis] = v;
    await app.runCommand({
      cmd: 'SetElementUv',
      modelUuid: model.uuid,
      index: selectedElement,
      face: activeFace,
      uv: next
    });
  }

  async function setTransformPart(
    part: 'rotation' | 'translation' | 'scale',
    axis: number,
    e: Event
  ) {
    if (!model || !currentTransform) return;
    const base = [...currentTransform[part]] as [number, number, number];
    const v = readNum(e, base[axis]);
    if (v === base[axis]) return;
    base[axis] = v;
    const transform: DisplayTransform = {
      rotation: [...currentTransform.rotation] as [number, number, number],
      translation: [...currentTransform.translation] as [number, number, number],
      scale: [...currentTransform.scale] as [number, number, number],
      [part]: base
    };
    await setField({ field: 'display', value: { target: activeDisplay, transform } });
  }

  async function importBbmodel(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file || !model) return;
    importBusy = true;
    importError = null;
    try {
      const source = await file.text();
      const modId = app.snapshot?.project.meta.modId ?? 'mod';
      let base = file.name.replace(/\.bbmodel$/i, '').replace(/[^a-zA-Z0-9_]+/g, '_').replace(/^_+|_+$/g, '').toLowerCase();
      if (!base) base = 'bbmodel_import';
      let id = `${modId}:${base}`;
      const existing = new Set(app.sortedNodes().filter((n) => n.kind === 'model').map((n) => n.id));
      let n = 2;
      while (existing.has(id)) {
        id = `${modId}:${base}_${n}`;
        n += 1;
      }
      const outcome = await app.runCommand({
        cmd: 'ImportBbModel',
        id,
        nameFa: `مدل ${base}`,
        nameEn: base,
        source,
        textureRef: model.textureRef
      });
      if (!outcome) {
        importError = app.errorField?.message ?? 'وارد کردن فایل .bbmodel نشد.';
        return;
      }
      const uuid = outcome.createdNodes?.[0];
      if (uuid) {
        app.select(uuid);
        app.open('model');
      }
    } catch (err) {
      importError = 'خواندن فایل .bbmodel نشد؛ دوباره امتحان کن.';
      void err;
    } finally {
      importBusy = false;
      input.value = '';
    }
  }

  function addBone() {
    if (!model) return;
    const bones = [...(model.bones ?? [])];
    let n = bones.length + 1;
    let name = `bone_${n}`;
    const names = new Set(bones.map((b) => b.name));
    while (names.has(name)) {
      n += 1;
      name = `bone_${n}`;
    }
    bones.push({ name, pivot: [0, 8, 0], parent: bones.length ? bones[bones.length - 1].name : null });
    void setField({ field: 'bones', value: bones });
  }

  function patchBone(index: number, patch: Partial<ModelBone>) {
    if (!model) return;
    const bones = (model.bones ?? []).map((b) => ({ ...b, pivot: [...b.pivot] as [number, number, number] }));
    if (!bones[index]) return;
    Object.assign(bones[index], patch);
    void setField({ field: 'bones', value: bones });
  }

  function removeBone(index: number) {
    if (!model) return;
    const bones = (model.bones ?? []).filter((_, i) => i !== index).map((b) => ({ ...b }));
    void setField({ field: 'bones', value: bones });
  }

  function setBonePivot(index: number, axis: number, e: Event) {
    if (!model) return;
    const bone = model.bones?.[index];
    if (!bone) return;
    const base = bone.pivot[axis];
    const v = readNum(e, base);
    if (v === base) return;
    const pivot: [number, number, number] = [...bone.pivot] as [number, number, number];
    pivot[axis] = v;
    patchBone(index, { pivot });
  }

  function setElementBone(e: Event) {
    if (!model || !element) return;
    const bone = (e.currentTarget as HTMLSelectElement).value;
    if (bone === (element.bone ?? '')) return;
    void patchElement(selectedElement, (draft) => {
      draft.bone = bone;
    });
  }

  function setResolution(axis: 0 | 1, e: Event) {
    if (!model) return;
    const raw = Math.round(readNum(e, axis === 0 ? atlasW : atlasH));
    const next: [number, number] = [axis === 0 ? raw : atlasW, axis === 1 ? raw : atlasH];
    const cur = model.resolution ?? [atlasW, atlasH];
    if (cur[0] === next[0] && cur[1] === next[1]) return;
    void setField({ field: 'resolution', value: next });
  }

  function presetHint(parent: string): string {
    return PRESETS.find((p) => p.id === parent)?.hint ?? 'والد دلخواه';
  }
</script>

{#if !model}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="model" size={38} /></div>
      <h3>هنوز مدلی نداری</h3>
      <p>از توی «شیءها» دکمهٔ «مدل» رو بزن تا یه مدل جعبه‌ای تازه بسازی و جعبه‌هاش رو ویرایش کنی.</p>
      <button class="btn primary" onclick={() => app.open('objects')}>
        <Icon name="cube" size={14} /> رفتن به شیءها
      </button>
    </div>
  </div>
{:else}
  <div class="model-panel" data-testid="model-section">
    <header class="model-head">
      <div class="row">
        <span class="m-ico"><Icon name="model" size={15} /></span>
        <div class="grow">
          <h3>{model.nameFa || model.nameEn}</h3>
          <div class="ltr mono faint tiny">{model.id}</div>
          {#if isEntity}
            <div class="faint tiny">ویرایشگر مدل و استخوان موجود — جعبه‌ها به استخوان‌ها وصل می‌شن و راهنمای UV روی بافت می‌شینه.</div>
          {/if}
        </div>
        <label class="btn small" class:disabled={importBusy}>
          <Icon name="export" size={13} />
          وارد کردن .bbmodel
          <input
            type="file"
            accept=".bbmodel,application/json"
            class="sr-file"
            onchange={importBbmodel}
            disabled={importBusy}
            data-testid="model-import-file"
          />
        </label>
      </div>
      {#if importError}
        <div class="field-error" data-testid="model-import-error"><Icon name="warning" size={12} /> {importError}</div>
      {/if}
    </header>

    {#if app.errorField}
      <div class="field-error" data-testid="model-command-error">
        <Icon name="warning" size={12} /> {app.errorField.message}
      </div>
    {/if}

    {#if isEntity}
      <section class="entity-card" data-testid="model-entity-section">
        <div class="section-row">
          <div>
            <div class="section-title">استخوان‌ها (بون‌ها)</div>
            <span class="hint">هر استخوان یه نقطهٔ لولا داره و جعبه‌ها بهش وصل می‌شن؛ حالت ایستا توی پیش‌نمایش زنده تکون می‌خوره.</span>
          </div>
          <button class="btn small primary" onclick={addBone} disabled={app.busy} data-testid="model-add-bone">
            <Icon name="plus" size={13} /> استخوان
          </button>
        </div>
        {#if (model.bones ?? []).length === 0}
          <div class="empty-members"><Icon name="info" size={13} /> هنوز استخوانی نداری؛ یه استخوان اضافه کن.</div>
        {:else}
          <div class="bone-list">
            {#each model.bones ?? [] as bone, i (i)}
              <div class="bone-row" data-testid={`model-bone-${i}`}>
                <input
                  class="input ltr"
                  value={bone.name}
                  onchange={(e) => patchBone(i, { name: e.currentTarget.value.trim() })}
                  data-testid={`model-bone-name-${i}`}
                  aria-label="اسم استخوان"
                />
                <div class="vec3">
                  {#each [0, 1, 2] as axis}
                    <input
                      class="input ltr"
                      type="number"
                      step="1"
                      value={bone.pivot[axis]}
                      onchange={(e) => setBonePivot(i, axis, e)}
                      data-testid={`model-bone-pivot-${i}-${axis}`}
                      aria-label={`pivot ${axis}`}
                    />
                  {/each}
                </div>
                <select
                  class="select"
                  value={bone.parent ?? ''}
                  onchange={(e) => patchBone(i, { parent: e.currentTarget.value || null })}
                  data-testid={`model-bone-parent-${i}`}
                  aria-label="استخوان والد"
                >
                  <option value="">بدون والد</option>
                  {#each model.bones ?? [] as other, j (j)}
                    {#if j !== i}
                      <option value={other.name}>{other.name}</option>
                    {/if}
                  {/each}
                </select>
                <button class="icon-btn small" onclick={() => removeBone(i)} aria-label="حذف استخوان" data-testid={`model-bone-remove-${i}`}>
                  <Icon name="trash" size={12} />
                </button>
              </div>
            {/each}
          </div>
        {/if}
        {#each errorsMatching('bones') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
        {/each}
        {#each localMessagesFor('bones') as msg}
          <div class="field-error"><Icon name="warning" size={12} /> {msg}</div>
        {/each}

        <div class="resolution-row">
          <div class="field">
            <label for="model-res-w">اندازهٔ بافت (رزولوشن) <span class="faint">عرض × ارتفاع</span></label>
            <div class="pair">
              <input
                id="model-res-w"
                class="input ltr"
                type="number"
                min="1"
                max="256"
                value={atlasW}
                onchange={(e) => setResolution(0, e)}
                data-testid="model-res-w"
              />
              <input
                class="input ltr"
                type="number"
                min="1"
                max="256"
                value={atlasH}
                onchange={(e) => setResolution(1, e)}
                data-testid="model-res-h"
                aria-label="ارتفاع رزولوشن"
              />
            </div>
            <span class="hint" data-testid="model-resolution">اندازهٔ فعلی: {atlasW.toLocaleString('fa-IR')}×{atlasH.toLocaleString('fa-IR')} — UVها باید داخلش جا بشن.</span>
            {#each errorsMatching('resolution') as err}
              <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
            {/each}
            {#each localMessagesFor('resolution') as msg}
              <div class="field-error"><Icon name="warning" size={12} /> {msg}</div>
            {/each}
          </div>
        </div>

        <section class="timeline-card" data-testid="model-animation-section">
          <div class="section-row">
            <div>
              <div class="section-title">خط زمانی انیمیشن</div>
              <span class="hint">برای هر استخوان کی‌فریم بذار؛ انیمیشن راه رفتن و ایستادن توی پیش‌نمایش زنده با همون سرعت پخش می‌شه.</span>
            </div>
            <button class="btn small primary" onclick={addAnimationClip} disabled={app.busy || animations.length >= ENTITY_CLIPS.length} data-testid="model-add-clip">
              <Icon name="plus" size={13} /> انیمیشن
            </button>
          </div>
          {#if animations.length === 0}
            <div class="empty-members"><Icon name="info" size={13} /> هنوز انیمیشنی نداری؛ دکمهٔ انیمیشن رو بزن تا «راه رفتن» ساخته بشه.</div>
          {:else}
            <div class="face-tabs clip-tabs" role="tablist" aria-label="انیمیشن‌ها">
              {#each animations as anim (anim.name)}
                <button
                  class="face-tab"
                  class:active={activeClipName === anim.name}
                  role="tab"
                  aria-selected={activeClipName === anim.name}
                  onclick={() => { app.animationClip = anim.name; }}
                  data-testid={`model-clip-${anim.name}`}
                >{ENTITY_CLIPS.find((c) => c.id === anim.name)?.label ?? anim.name}</button>
              {/each}
            </div>
            <div class="timeline-controls">
              <button class="btn small" onclick={() => (app.animationPlaying = !app.animationPlaying)} data-testid="model-play-toggle">
                {app.animationPlaying ? 'توقف' : 'پخش'}
              </button>
              <label class="speed-field">
                <span>سرعت</span>
                <input
                  class="input ltr"
                  type="number"
                  min="0.25"
                  max="2"
                  step="0.25"
                  value={app.animationSpeed}
                  onchange={(e) => (app.animationSpeed = Math.max(0.25, Math.min(2, Number(e.currentTarget.value) || 1)))}
                  data-testid="model-speed"
                />
              </label>
              <span class="hint ltr mono" data-testid="model-animation-status">
                {activeClipName} · {activeClip?.length?.toLocaleString('fa-IR')}s · {app.animationSpeed.toLocaleString('fa-IR')}×
              </span>
              <button class="btn small primary" onclick={addKeyframe} disabled={app.busy || (model.bones?.length ?? 0) === 0} data-testid="model-add-keyframe">
                <Icon name="plus" size={13} /> کی‌فریم
              </button>
            </div>
            <div class="timeline-tracks" data-testid="model-timeline">
              {#if (activeClip?.tracks ?? []).length === 0}
                <div class="empty-members"><Icon name="info" size={13} /> این انیمیشن هنوز کی‌فریمی نداره.</div>
              {:else}
                {#each activeClip.tracks as track, ti (track.bone)}
                  <div class="track-row" data-testid={`model-track-${ti}`}>
                    <div class="track-bone">{track.bone}</div>
                    {#each track.keyframes as kf, ki (ki)}
                      <div class="keyframe-row" data-testid={`model-keyframe-${ti}-${ki}`}>
                        <label>
                          <span>زمان</span>
                          <input
                            class="input ltr"
                            type="number"
                            min="0"
                            max={activeClip.length}
                            step="0.05"
                            value={kf.time}
                            onchange={(e) => moveKeyframe(ti, ki, { time: Number(e.currentTarget.value) })}
                            data-testid={`model-keyframe-time-${ti}-${ki}`}
                          />
                        </label>
                        {#each [0, 1, 2] as axis}
                          <label>
                            <span>{axis === 0 ? 'چرخش X' : axis === 1 ? 'چرخش Y' : 'چرخش Z'}</span>
                            <input
                              class="input ltr"
                              type="number"
                              min="-180"
                              max="180"
                              step="1"
                              value={kf.rotation[axis]}
                              onchange={(e) => {
                                const rot = [...kf.rotation] as [number, number, number];
                                rot[axis] = Number(e.currentTarget.value);
                                moveKeyframe(ti, ki, { rotation: rot });
                              }}
                              data-testid={`model-keyframe-rot-${ti}-${ki}-${axis}`}
                            />
                          </label>
                        {/each}
                        <label>
                          <span>نرمی حرکت</span>
                          <select
                            class="select"
                            value={kf.easing}
                            onchange={(e) => moveKeyframe(ti, ki, { easing: e.currentTarget.value })}
                            data-testid={`model-keyframe-easing-${ti}-${ki}`}
                          >
                            <option value="linear">یکنواخت</option>
                            <option value="ease_in">آرام شروع شود</option>
                            <option value="ease_out">آرام تمام شود</option>
                            <option value="ease_in_out">آرام شروع و تمام شود</option>
                          </select>
                        </label>
                        <button class="icon-btn small" onclick={() => removeKeyframe(ti, ki)} aria-label="حذف کی‌فریم" data-testid={`model-keyframe-remove-${ti}-${ki}`}>
                          <Icon name="trash" size={12} />
                        </button>
                      </div>
                    {/each}
                  </div>
                {/each}
              {/if}
            </div>
          {/if}
          {#each errorsMatching('animations') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
          {#if timelineError}
            <div class="field-error"><Icon name="warning" size={12} /> {timelineError.message}</div>
          {/if}
        </section>
      </section>
    {/if}

    <div class="field">
      <label for="model-preset">قالب آمادهٔ مدل</label>
      <select id="model-preset" class="select" value={model.parent} onchange={setParent} data-testid="model-preset" data-field="parent">
        {#each PRESETS as p (p.id)}
          <option value={p.id}>{p.label}</option>
        {/each}
        {#if !PRESETS.some((p) => p.id === model.parent)}
          <option value={model.parent}>{model.parent}</option>
        {/if}
      </select>
      <span class="hint">{presetHint(model.parent)}</span>
      {#each fieldErrors('parent') as err}
        <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
      {/each}
    </div>

    <div class="field" class:has-error={fieldErrors('textureRef').length > 0}>
      <label for="model-texture">بافت مدل</label>
      <div class="row">
        {#if texNode}
          <PixelSwatch pixels={texNode.pixels} size={texNode.size} display={34} label="بافت مدل" />
        {/if}
        <select id="model-texture" class="select grow" value={model.textureRef ?? ''} onchange={setTexture} data-testid="model-texture" data-field="textureRef">
          <option value="">بدون بافت</option>
          {#each textures as t (t.uuid)}
            <option value={t.uuid}>{t.id}</option>
          {/each}
        </select>
      </div>
      {#each fieldErrors('textureRef') as err}
        <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
      {/each}
    </div>

    <div class="section-row">
      <div>
        <div class="section-title">جعبه‌های مدل</div>
        <span class="hint">محدودهٔ مجاز هر جعبه -۱۶ تا ۳۲؛ شروع نباید از پایان بزرگ‌تر باشه.</span>
      </div>
      <button class="btn small primary" onclick={addElement} disabled={app.busy} data-testid="model-add-element">
        <Icon name="plus" size={13} /> جعبه
      </button>
    </div>
    {#each warningsMatching('elements') as warn}
      <div class="field-warn"><Icon name="info" size={12} /> {warn.messageFa}</div>
    {/each}
    <div class="element-list">
      {#each model.elements as el, i (i)}
        <div class="element-row" class:active={selectedElement === i} data-testid={`model-element-${i}`}>
          <button class="el-main" onclick={() => (selectedElement = i)} data-testid={`model-element-select-${i}`}>
            <span class="el-dot"></span>
            <span class="el-name">{el.name}</span>
            <span class="ltr mono faint tiny">
              [{el.from.map((v) => fa(v)).join('، ')}] → [{el.to.map((v) => fa(v)).join('، ')}]
            </span>
          </button>
          {#if model.elements.length > 1}
            <button class="icon-btn" onclick={() => removeElement(i)} title="حذف جعبه" aria-label="حذف جعبه" data-testid={`model-element-remove-${i}`}>
              <Icon name="trash" size={13} />
            </button>
          {/if}
        </div>
      {/each}
    </div>

    {#if element}
      <div class="box-editor" data-testid="model-element-editor">
        <div class="section-title">مختصات جعبهٔ {element.name}</div>
        {#if isEntity}
          <div class="field">
            <label for="model-element-bone">استخوان این جعبه</label>
            <select id="model-element-bone" class="select" value={element.bone ?? ''} onchange={setElementBone} data-testid="model-element-bone">
              <option value="">بدون استخوان</option>
              {#each model.bones ?? [] as bone (bone.name)}
                <option value={bone.name}>{bone.name}</option>
              {/each}
            </select>
          </div>
        {/if}
        <div class="two-col">
          {#each ['from', 'to'] as key}
            <div class="field" class:has-error={errorsMatching(`elements[${selectedElement}].${key}`).length > 0 || localError(`elements[${selectedElement}].${key}`)}>
              <label>{key === 'from' ? 'از (شروع)' : 'تا (پایان)'}</label>
              <div class="vec3">
                {#each [0, 1, 2] as axis}
                  <input
                    class="input ltr"
                    type="number"
                    step="0.5"
                    min="-16"
                    max="32"
                    value={element[key as 'from' | 'to'][axis]}
                    onchange={(e) => setVec3(selectedElement, key as 'from' | 'to', axis, e)}
                    data-testid={`model-${key}-${axis}`}
                    data-field={`elements[${selectedElement}].${key}[${axis}]`}
                    aria-label={`${key} ${axis}`}
                  />
                {/each}
              </div>
            </div>
          {/each}
        </div>
        {#each errorsMatching(`elements[${selectedElement}].from`).concat(errorsMatching(`elements[${selectedElement}].to`)) as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
        {/each}
        {#each localMessagesFor(`elements[${selectedElement}].from`).concat(localMessagesFor(`elements[${selectedElement}].to`)) as msg}
          <div class="field-error"><Icon name="warning" size={12} /> {msg}</div>
        {/each}

        <div class="two-col">
          <div class="field" class:has-error={errorsMatching(`elements[${selectedElement}].rotation`).length > 0}>
            <label>چرخش <span class="faint">(فقط یک محور)</span></label>
            <div class="vec3">
              {#each [0, 1, 2] as axis}
                <input
                  class="input ltr"
                  type="number"
                  step="22.5"
                  min="-45"
                  max="45"
                  value={(element.rotation ?? [0, 0, 0])[axis]}
                  onchange={(e) => setVec3(selectedElement, 'rotation', axis, e)}
                  data-testid={`model-rotation-${axis}`}
                  data-field={`elements[${selectedElement}].rotation`}
                  aria-label={`rotation ${axis}`}
                />
              {/each}
            </div>
          </div>
          <div class="field" class:has-error={errorsMatching(`elements[${selectedElement}].origin`).length > 0}>
            <label>نقطهٔ چرخش</label>
            <div class="vec3">
              {#each [0, 1, 2] as axis}
                <input
                  class="input ltr"
                  type="number"
                  step="0.5"
                  min="-16"
                  max="32"
                  value={(element.origin ?? [8, 8, 8])[axis]}
                  onchange={(e) => setVec3(selectedElement, 'origin', axis, e)}
                  data-testid={`model-origin-${axis}`}
                  data-field={`elements[${selectedElement}].origin`}
                  aria-label={`origin ${axis}`}
                />
              {/each}
            </div>
          </div>
        </div>
        {#each errorsMatching(`elements[${selectedElement}].rotation`).concat(errorsMatching(`elements[${selectedElement}].origin`)) as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
        {/each}
        {#each localMessagesFor(`elements[${selectedElement}].rotation`).concat(localMessagesFor(`elements[${selectedElement}].origin`)) as msg}
          <div class="field-error"><Icon name="warning" size={12} /> {msg}</div>
        {/each}

        <div class="section-title">UV هر ضلع + اطلس بافت</div>
        <div class="uv-editor">
          <div class="face-tabs" role="tablist" aria-label="ضلع جعبه">
            {#each FACES as f (f.id)}
              <button
                class="face-tab"
                class:active={activeFace === f.id}
                role="tab"
                aria-selected={activeFace === f.id}
                onclick={() => (activeFace = f.id)}
                data-testid={`model-face-${f.id}`}
              >{f.label}</button>
            {/each}
          </div>
          <div
            class="atlas-wrap"
            data-testid="model-atlas"
            data-res-w={atlasW}
            data-res-h={atlasH}
            style={`width:${atlasDisplayW}px;height:${atlasDisplayH}px`}
          >
            {#if texNode}
              <PixelSwatch pixels={texNode.pixels} size={texNode.size} display={atlasDisplayW} displayHeight={atlasDisplayH} label="اطلس بافت" />
            {:else}
              <div class="atlas-empty"><Icon name="texture" size={26} /> بدون بافت</div>
            {/if}
            <svg
              class="atlas-overlay"
              viewBox={`0 0 ${atlasW} ${atlasH}`}
              preserveAspectRatio="none"
              aria-label="کادر UV روی بافت"
              data-testid="model-uv-guides"
              data-view-w={atlasW}
              data-view-h={atlasH}
            >
              {#if isEntity}
                {#each model.elements as guideEl, gi (gi)}
                  {@const guv = guideEl.faces[activeFace] ?? [0, 0, 0, 0]}
                  <rect
                    x={Math.min(guv[0], guv[2])}
                    y={Math.min(guv[1], guv[3])}
                    width={Math.abs(guv[2] - guv[0])}
                    height={Math.abs(guv[3] - guv[1])}
                    fill={selectedElement === gi ? 'rgba(126,180,255,0.18)' : 'rgba(113,224,178,0.10)'}
                    stroke={selectedElement === gi ? '#9ecbff' : '#71e0b2'}
                    stroke-width="0.4"
                    stroke-dasharray="1 0.8"
                    data-testid={`uv-guide-${gi}`}
                    data-x={guv[0]}
                    data-y={guv[1]}
                    data-w={guv[2]}
                    data-h={guv[3]}
                    data-bone={guideEl.bone ?? ''}
                  />
                {/each}
              {/if}
              <rect
                x={Math.min(activeUv[0], activeUv[2])}
                y={Math.min(activeUv[1], activeUv[3])}
                width={Math.abs(activeUv[2] - activeUv[0])}
                height={Math.abs(activeUv[3] - activeUv[1])}
                fill="rgba(255,180,84,0.24)"
                stroke="#ffb454"
                stroke-width="0.5"
                data-testid="model-atlas-uv-rect"
              />
            </svg>
          </div>
          {#if isEntity}
            <div class="hint" data-testid="model-uv-guide-caption">راهنمای UV همهٔ جعبه‌ها روی بافت {atlasW.toLocaleString('fa-IR')}×{atlasH.toLocaleString('fa-IR')} — مربع‌های سبز/آبی.</div>
          {/if}
          <div class="uv-inputs">
            {#each ['u شروع', 'v شروع', 'u پایان', 'v پایان'] as label, axis}
              <div class="field" class:has-error={fieldErrors(`elements[${selectedElement}].faces.${activeFace}`).length > 0}>
                <label>{label}</label>
                <input
                  class="input ltr"
                  type="number"
                  min="0"
                  max="64"
                  step="0.5"
                  value={activeUv[axis]}
                  onchange={(e) => setUv(axis, e)}
                  data-testid={`model-uv-${axis}`}
                  data-field={`elements[${selectedElement}].faces.${activeFace}`}
                />
              </div>
            {/each}
          </div>
          {#each fieldErrors(`elements[${selectedElement}].faces.${activeFace}`) as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
          {#each localMessagesFor(`elements[${selectedElement}].faces.${activeFace}`) as msg}
            <div class="field-error"><Icon name="warning" size={12} /> {msg}</div>
          {/each}
        </div>
      </div>
    {/if}

    <div class="section-title">جای نمایش مدل</div>
    <div class="face-tabs" role="tablist" aria-label="جای نمایش">
      {#each DISPLAY_TARGETS as t (t.id)}
        <button class="face-tab" class:active={activeDisplay === t.id} role="tab" aria-selected={activeDisplay === t.id} onclick={() => (activeDisplay = t.id as 'gui' | 'hand' | 'ground')} data-testid={`model-display-tab-${t.id}`}>
          {t.label}
        </button>
      {/each}
    </div>
    {#if currentTransform}
      <div class="display-editor" data-testid="model-display-editor">
        {#each [
          { key: 'rotation' as const, label: 'چرخش', step: 5 },
          { key: 'translation' as const, label: 'جابه‌جایی', step: 0.5 },
          { key: 'scale' as const, label: 'اندازه', step: 0.05 }
        ] as row}
          <div class="field">
            <label>{row.label}</label>
            <div class="vec3">
              {#each [0, 1, 2] as axis}
                <input
                  class="input ltr"
                  type="number"
                  step={row.step}
                  value={currentTransform[row.key][axis]}
                  onchange={(e) => setTransformPart(row.key, axis, e)}
                  data-testid={`model-display-${activeDisplay}-${row.key}-${axis}`}
                  data-field={`display.${activeDisplay}.${row.key}${axis === 0 ? '' : axis === 1 ? '' : ''}`}
                  aria-label={`${row.label} ${axis}`}
                />
              {/each}
            </div>
          </div>
        {/each}
        {#each errorsMatching(`display.${activeDisplay}`) as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
        {/each}
        {#each localMessagesFor(`display.${activeDisplay}`) as msg}
          <div class="field-error"><Icon name="warning" size={12} /> {msg}</div>
        {/each}
      </div>
    {/if}

    {#if issues.length > 0}
      <div class="issue-box" data-testid="model-issues">
        {#each issues as err (err.code + err.field)}
          <div class={err.severity === 'error' ? 'field-error' : 'field-warn'}>
            <Icon name={err.severity === 'error' ? 'warning' : 'info'} size={12} />
            <span><span class="ltr mono faint">{err.field}</span> — {err.messageFa}</span>
          </div>
        {/each}
      </div>
    {/if}
    <p class="hint">
      این اعداد همون چیزیه که بازی برای مدل جعبه‌ای قبول می‌کنه؛ اگه از محدوده بیرون بزنی، همین‌جا به فارسی می‌گیم کجا رو درست کنی.
    </p>
  </div>
{/if}

<style>
  .model-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .model-head h3 {
    margin: 0;
    font-size: 12.5px;
  }
  .m-ico {
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border-radius: 9px;
    color: #9ecbff;
    background: rgba(110, 170, 250, 0.15);
    border: 1px solid rgba(140, 190, 255, 0.3);
    flex: 0 0 auto;
  }
  .section-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }
  .section-title {
    font-size: 11.5px;
    font-weight: 700;
    margin-top: 2px;
  }
  .two-col {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 7px;
  }
  .vec3 {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 4px;
  }
  .vec3 .input {
    padding: 4px 4px;
    font-size: 10.5px;
    text-align: center;
    min-width: 0;
  }
  .element-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .element-row {
    display: flex;
    align-items: center;
    gap: 4px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.14);
    padding: 3px;
    transition: border-color var(--t-fast) var(--ease), background var(--t-fast) var(--ease);
  }
  .element-row.active {
    border-color: rgba(255, 180, 84, 0.45);
    background: var(--accent-soft);
  }
  .el-main {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 5px;
    border: none;
    background: transparent;
    color: var(--text);
    padding: 3px 4px;
    text-align: right;
  }
  .el-dot {
    width: 7px;
    height: 7px;
    border-radius: 2px;
    background: var(--accent);
    flex: 0 0 auto;
  }
  .el-name {
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
  }
  .box-editor {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 8px;
    border-radius: 11px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .model-panel .field label {
    display: block;
    font-size: 10.5px;
    color: var(--muted);
    margin-bottom: 3px;
  }
  .face-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .face-tab {
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    border-radius: 99px;
    padding: 2px 8px;
    font-size: 10px;
  }
  .face-tab.active {
    color: var(--accent);
    border-color: rgba(255, 180, 84, 0.4);
    background: var(--accent-soft);
  }
  .uv-editor {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .sr-file {
    position: absolute;
    width: 1px;
    height: 1px;
    opacity: 0;
    pointer-events: none;
  }
  .entity-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 9px;
    border-radius: 11px;
    border: 1px solid rgba(113, 224, 178, 0.25);
    background: rgba(113, 224, 178, 0.04);
  }
  .bone-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .bone-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr) minmax(0, 0.9fr) auto;
    gap: 5px;
    align-items: center;
    padding: 5px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.35);
  }
  .bone-row .input,
  .bone-row .select {
    padding: 4px 6px;
    font-size: 10.5px;
  }
  .resolution-row .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 5px;
    max-width: 160px;
  }
  .empty-members {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 7px;
    border-radius: 9px;
    border: 1px dashed var(--border);
    color: var(--muted);
    font-size: 10.5px;
  }
  .btn.disabled {
    opacity: 0.55;
    pointer-events: none;
  }
  .atlas-wrap {
    position: relative;
    width: 176px;
    height: 176px;
    margin: 0 auto;
    border-radius: 9px;
    overflow: hidden;
    border: 1px solid var(--border);
    background-color: #0a1018;
    background-image: linear-gradient(45deg, rgba(255, 255, 255, 0.04) 25%, transparent 25%),
      linear-gradient(-45deg, rgba(255, 255, 255, 0.04) 25%, transparent 25%),
      linear-gradient(45deg, transparent 75%, rgba(255, 255, 255, 0.04) 75%),
      linear-gradient(-45deg, transparent 75%, rgba(255, 255, 255, 0.04) 75%);
    background-size: 10px 10px;
    background-position: 0 0, 0 5px, 5px -5px, -5px 0;
    display: grid;
    place-items: center;
  }
  .atlas-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    color: var(--muted);
    font-size: 10px;
  }
  .atlas-overlay {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .uv-inputs {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 4px;
  }
  .uv-inputs .input {
    padding: 4px;
    font-size: 10px;
    text-align: center;
  }
  .display-editor {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border-radius: 11px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
  }
  .issue-box {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid rgba(255, 120, 100, 0.25);
    background: rgba(255, 100, 80, 0.05);
    font-size: 10.5px;
  }
  .tiny {
    font-size: 9.5px;
  }

  .timeline-card {
    margin-top: 14px;
    padding: 12px;
    border: 1px solid var(--line);
    border-radius: 14px;
    background: color-mix(in srgb, var(--panel) 70%, transparent);
  }
  .timeline-controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 10px 0;
  }
  .speed-field {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--muted);
  }
  .speed-field .input {
    width: 64px;
  }
  .timeline-tracks {
    display: grid;
    gap: 10px;
  }
  .track-row {
    display: grid;
    gap: 6px;
    padding: 8px;
    border-radius: 12px;
    background: rgba(10, 16, 26, 0.45);
  }
  .track-bone {
    font-weight: 700;
    font-size: 12px;
    color: var(--accent);
  }
  .keyframe-row {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 6px;
  }
  .keyframe-row label {
    display: grid;
    gap: 2px;
    font-size: 11px;
    color: var(--muted);
  }
  .keyframe-row .input,
  .keyframe-row .select {
    width: 86px;
  }
</style>
