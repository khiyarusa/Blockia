<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    EmitterTargetKind,
    Node,
    ParticleFieldUpdate,
    ParticleMotion,
    ParticleNode,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  const MOTIONS: { id: ParticleMotion; label: string; hint: string }[] = [
    { id: 'rise', label: 'بالا رفتن (مثل شعله)', hint: 'ذره آروم به سمت بالا حرکت می‌کنه.' },
    { id: 'fall', label: 'پایین افتادن (مثل برف)', hint: 'ذره آروم به سمت پایین می‌افته.' },
    { id: 'spiral', label: 'چرخش مارپیچی', hint: 'ذره دور یه دایره می‌چرخه و آروم بالا می‌ره.' },
    { id: 'burst', label: 'پخش‌شدن از یک نقطه', hint: 'ذره‌ها از مرکز با سرعت به همه طرف پخش می‌شن.' }
  ];
  const EMITTER_KINDS: { id: EmitterTargetKind; label: string }[] = [
    { id: 'none', label: 'بدون اتصال' },
    { id: 'block', label: 'روی بلوک' },
    { id: 'item', label: 'روی آیتم' },
    { id: 'mob', label: 'روی موجود' }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newMotion = $state<ParticleMotion>('rise');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let motionDraft = $state<ParticleMotion>('rise');
  let colorDraft = $state('#ff8a3c');
  let frameCountDraft = $state(4);
  let frameTicksDraft = $state(4);
  let speedDraft = $state(0.06);
  let emitterKindDraft = $state<EmitterTargetKind>('none');
  let emitterTargetDraft = $state<string | null>(null);
  let currentFrame = $state(0);
  let timer: ReturnType<typeof setInterval> | null = null;

  const particles = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'particle' }> => n.kind === 'particle')
  );
  const fx = $derived.by<ParticleNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'particle') return sel;
    return particles[0] ?? null;
  });
  const preview = $derived(fx ? app.snapshot?.particlePreview?.[fx.uuid] ?? null : null);
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!fx || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === fx.uuid);
  });
  const targets = $derived.by(() => {
    if (!app.snapshot) return [];
    const kind = emitterKindDraft;
    if (kind === 'none') return [];
    const wanted = kind === 'block' ? 'block' : kind === 'item' ? 'item' : 'mob';
    return app
      .sortedNodes()
      .filter((n) => n.kind === wanted)
      .map((n) => ({
        uuid: n.uuid,
        label: `${'nameFa' in n ? n.nameFa || n.nameEn : n.kind} — ${n.kind === 'lang_entry' ? n.key : 'id' in n ? n.id : n.uuid}`
      }));
  });

  function syncFrom(p: ParticleNode | null) {
    if (!p) return;
    untrack(() => {
      nameFaDraft = p.nameFa;
      nameEnDraft = p.nameEn;
      motionDraft = p.motion;
      colorDraft = p.color;
      frameCountDraft = p.frameCount;
      frameTicksDraft = p.frameTicks;
      speedDraft = Number(p.speed.toFixed(4));
      emitterKindDraft = p.emitterKind;
      emitterTargetDraft = p.emitterTargetUuid;
    });
  }

  $effect(() => {
    const uuid = fx?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(fx);
  });

  $effect(() => {
    if (timer) {
      clearInterval(timer);
      timer = null;
    }
    const count = Math.max(1, preview?.frameCount ?? frameCountDraft);
    const ticks = Math.max(1, preview?.frameTicks ?? frameTicksDraft);
    // 1 tick = 50ms at 20 TPS; preview loops the frame sequence visually.
    timer = setInterval(() => {
      currentFrame = (currentFrame + 1) % count;
    }, Math.max(60, ticks * 50));
    return () => {
      if (timer) {
        clearInterval(timer);
        timer = null;
      }
    };
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function safeColor(value: string): string {
    return /^#[0-9a-fA-F]{6}$/.test(value.trim()) ? value.trim() : '#ff8a3c';
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !fx) return null;
    return {
      code: 'command.particle',
      severity: 'error',
      nodeUuid: fx.uuid,
      path: '',
      field: local.field ?? '',
      messageFa: local.message,
      technical: '',
      fix: null
    } as ValidationIssue;
  }

  function issuesFor(field: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field === field);
    const local = localIssue();
    if (local && local.field === field && !out.some((i) => i.messageFa === local.messageFa)) out.push(local);
    return out;
  }

  async function setField(update: ParticleFieldUpdate) {
    if (!fx) return;
    await app.runCommand({ cmd: 'SetParticleField', uuid: fx.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn', value: string) {
    if (!fx) return;
    const v = value.trim();
    if (v !== fx[field]) await setField({ field, value: v } as ParticleFieldUpdate);
  }

  async function commitNumber(field: 'frameCount' | 'frameTicks' | 'speed', raw: string) {
    if (!fx) return;
    const parsed = Number(raw);
    if (!Number.isFinite(parsed)) return;
    const v = field === 'speed' ? parsed : Math.round(parsed);
    if (v === fx[field]) return;
    if (field === 'frameCount') frameCountDraft = v;
    else if (field === 'frameTicks') frameTicksDraft = v;
    else speedDraft = v;
    await setField({ field, value: v } as ParticleFieldUpdate);
  }

  async function commitColor(value: string) {
    colorDraft = value;
    if (fx && value.trim() !== fx.color) await setField({ field: 'color', value: value.trim() });
  }

  async function commitMotion(value: string) {
    motionDraft = value as ParticleMotion;
    if (fx && value !== fx.motion) await setField({ field: 'motion', value: value as ParticleMotion });
  }

  async function commitEmitterKind(kind: EmitterTargetKind) {
    if (!fx) return;
    emitterKindDraft = kind;
    if (fx.emitterKind === kind && fx.emitterTargetUuid === emitterTargetDraft) return;
    if (fx.emitterTargetUuid) {
      emitterTargetDraft = null;
      await setField({ field: 'emitterTargetUuid', value: null });
    }
    if (kind !== fx.emitterKind) await setField({ field: 'emitterKind', value: kind });
  }

  async function commitEmitterTarget(uuid: string | null) {
    emitterTargetDraft = uuid || null;
    if (fx && (uuid || null) !== fx.emitterTargetUuid) {
      await setField({ field: 'emitterTargetUuid', value: uuid || null });
    }
  }

  async function createParticle() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:particle`;
    const outcome = await app.runCommand({
      cmd: 'CreateParticle',
      id,
      nameFa: newFa.trim() || 'ذرهٔ تازه',
      nameEn: newEn.trim() || 'New Particle',
      motion: newMotion
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن ذره نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'particles');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeParticle() {
    if (!fx) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: fx.uuid });
    if (outcome) {
      app.notify('info', 'ذره حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = particles.find((p) => p.uuid !== fx.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const totalTicks = $derived(Math.max(1, frameCountDraft) * Math.max(1, frameTicksDraft));
  const frameSeconds = $derived(frameTicksDraft / 20);
</script>

{#if !fx}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="particle" size={38} /></div>
      <h3>هنوز ذره‌ای نساختی</h3>
      <p>یه ذره با فریم‌های متحرک، حرکت و اتصال به بلوک/آیتم/موجود بساز و پیش‌نمایشش رو ببین.</p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-particle">
        <Icon name="plus" size={14} /> ذرهٔ تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="particle-create-card">
          <div class="field">
            <label for="particle-new-motion">حرکت</label>
            <select id="particle-new-motion" class="select" bind:value={newMotion} data-testid="new-particle-motion">
              {#each MOTIONS as m (m.id)}<option value={m.id}>{m.label}</option>{/each}
            </select>
          </div>
          <div class="field">
            <label for="particle-new-fa">اسم فارسی</label>
            <input id="particle-new-fa" class="input" bind:value={newFa} data-testid="new-particle-fa" placeholder="جرقهٔ اخگر" />
          </div>
          <div class="field">
            <label for="particle-new-en">اسم انگلیسی</label>
            <input id="particle-new-en" class="input ltr" bind:value={newEn} data-testid="new-particle-en" placeholder="Ember Sparkle" />
          </div>
          <div class="field">
            <label for="particle-new-id">شناسه</label>
            <input id="particle-new-id" class="input ltr mono" bind:value={newId} data-testid="new-particle-id" placeholder="firecraft:ember_sparkle" />
          </div>
          {#if createError}
            <div class="field-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createParticle} disabled={app.busy} data-testid="create-particle-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="particle-panel" data-testid="particle-section">
    <header class="particle-head">
      <div class="row">
        <span class="p-ico" style={`color:${safeColor(colorDraft)}`}><Icon name="particle" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ ذره {fx.nameFa || fx.nameEn}</h3>
          <div class="ltr mono faint tiny">{fx.id}</div>
        </div>
        <button class="icon-btn danger" onclick={removeParticle} aria-label="حذف ذره" data-testid="particle-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="particle-pills">
        <span class="pill accent">{MOTIONS.find((m) => m.id === motionDraft)?.label}</span>
        <span class="pill">فریم {fa(frameCountDraft)}×{fa(frameTicksDraft)} تیک</span>
        <span class="pill">عمر کل {fa(totalTicks)} تیک</span>
      </div>
    </header>

    <section class="card" data-testid="particle-preview-section">
      <div class="section-title">پیش‌نمایش فریم‌ها و زمان‌بندی</div>
      <span class="hint">هر فریم چند تیک نمایش داده می‌شه و بعد فریم بعدی میاد؛ کل عمر ذره برابر تعداد فریم ضربدر مدت هر فریمه.</span>
      <div
        class="frame-preview"
        data-testid="particle-frame-preview"
        data-frame-count={fx.frameCount}
        data-frame-ticks={fx.frameTicks}
        data-total-ticks={totalTicks}
        data-current-frame={currentFrame}
      >
        {#if preview}
          <PixelSwatch pixels={preview.frames[currentFrame % preview.frames.length]} size={preview.size} display={72} radius={14} label="فریم ذره" />
        {:else}
          <span class="fallback-dot" style={`background:${safeColor(colorDraft)}`}></span>
        {/if}
        <div class="frame-strip">
          {#each Array.from({ length: Math.max(1, preview?.frameCount ?? frameCountDraft) }) as _, i (i)}
            <span class="frame-chip" class:active={currentFrame === i}>
              فریم {fa(i + 1)}
            </span>
          {/each}
        </div>
      </div>
      <div class="timing-note" data-testid="particle-timing-note">
        <Icon name="info" size={13} />
        هر فریم {fa(frameTicksDraft)} تیک ({fa(frameSeconds)} ثانیه) نمایش داده می‌شه؛ کل عمر ذره {fa(totalTicks)} تیک ـه و بعد از فریم آخر محو می‌شه.
      </div>
      <div class="timing-pills" data-testid="particle-total-ticks">
        <span class="pill">{fa(frameCountDraft)} فریم</span>
        <span class="pill">{fa(frameTicksDraft)} تیک هر فریم</span>
        <span class="pill">{fa(totalTicks)} تیک عمر کل</span>
      </div>
    </section>

    <section class="card">
      <div class="section-title">مشخصات و حرکت ذره</div>
      <div class="two-col">
        <div class="field">
          <label for="particle-name-fa">اسم فارسی</label>
          <input id="particle-name-fa" class="input" bind:value={nameFaDraft} onchange={() => commitText('nameFa', nameFaDraft)} data-testid="particle-name-fa" />
        </div>
        <div class="field">
          <label for="particle-name-en">اسم انگلیسی</label>
          <input id="particle-name-en" class="input ltr" bind:value={nameEnDraft} onchange={() => commitText('nameEn', nameEnDraft)} data-testid="particle-name-en" />
        </div>
      </div>
      <div class="field">
        <label for="particle-motion">حرکت ذره</label>
        <select
          id="particle-motion"
          class="select"
          value={motionDraft}
          onchange={(e) => commitMotion((e.currentTarget as HTMLSelectElement).value)}
          data-testid="particle-motion"
        >
          {#each MOTIONS as m (m.id)}<option value={m.id}>{m.label}</option>{/each}
        </select>
        <span class="hint">{MOTIONS.find((m) => m.id === motionDraft)?.hint}</span>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="particle-color">رنگ ذره</label>
          <div class="color-row">
            <input
              type="color"
              class="color-pick"
              value={safeColor(colorDraft)}
              onchange={(e) => commitColor((e.currentTarget as HTMLInputElement).value)}
              data-testid="particle-color-pick"
              aria-label="انتخاب رنگ ذره"
            />
            <input
              id="particle-color"
              class="input ltr mono"
              value={colorDraft}
              oninput={(e) => (colorDraft = (e.currentTarget as HTMLInputElement).value)}
              onchange={(e) => commitColor((e.currentTarget as HTMLInputElement).value)}
              data-testid="particle-color"
            />
            <span class="color-swatch" style={`background:${safeColor(colorDraft)}`}></span>
          </div>
          {#each issuesFor('color') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="particle-speed">سرعت حرکت</label>
          <input
            id="particle-speed"
            class="input"
            type="number"
            step="0.01"
            bind:value={speedDraft}
            onchange={(e) => commitNumber('speed', (e.currentTarget as HTMLInputElement).value)}
            data-testid="particle-speed"
          />
          <span class="hint">۰ تا ۲؛ ۰٫۰۶ یه حرکت نرم و آرومه.</span>
          {#each issuesFor('speed') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="particle-frame-count">تعداد فریم‌ها (۱ تا ۸)</label>
          <input
            id="particle-frame-count"
            class="input"
            type="number"
            min="1"
            max="8"
            bind:value={frameCountDraft}
            onchange={(e) => commitNumber('frameCount', (e.currentTarget as HTMLInputElement).value)}
            data-testid="particle-frame-count"
          />
          {#each issuesFor('frameCount') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="particle-frame-ticks">مدت هر فریم (تیک؛ ۲۰ = یک ثانیه)</label>
          <input
            id="particle-frame-ticks"
            class="input"
            type="number"
            min="1"
            max="20"
            bind:value={frameTicksDraft}
            onchange={(e) => commitNumber('frameTicks', (e.currentTarget as HTMLInputElement).value)}
            data-testid="particle-frame-ticks"
          />
          {#each issuesFor('frameTicks') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="particle-emitter-section">
      <div class="section-title">اتصال ذره به بلوک، آیتم یا موجود</div>
      <span class="hint">می‌تونی ذره رو به یه شیء پروژه وصل کنی تا اونجا پخش بشه؛ ابزار قبل از خروجی چک می‌کنه که هدف وجود داشته باشه و از همون نوع باشه.</span>
      <div class="two-col">
        <div class="field">
          <label for="particle-emitter-kind">نوع اتصال</label>
          <select
            id="particle-emitter-kind"
            class="select"
            value={emitterKindDraft}
            onchange={(e) => commitEmitterKind((e.currentTarget as HTMLSelectElement).value as EmitterTargetKind)}
            data-testid="particle-emitter-kind"
          >
            {#each EMITTER_KINDS as k (k.id)}<option value={k.id}>{k.label}</option>{/each}
          </select>
        </div>
        <div class="field">
          <label for="particle-emitter-target">هدف اتصال</label>
          <select
            id="particle-emitter-target"
            class="select"
            value={emitterTargetDraft ?? ''}
            disabled={emitterKindDraft === 'none'}
            onchange={(e) => commitEmitterTarget((e.currentTarget as HTMLSelectElement).value || null)}
            data-testid="particle-emitter-target"
          >
            <option value="">انتخاب هدف…</option>
            {#each targets as t (t.uuid)}
              <option value={t.uuid}>{t.label}</option>
            {/each}
          </select>
        </div>
      </div>
      <div class="timing-note" data-testid="particle-emitter-note">
        <Icon name="info" size={13} />
        {#if emitterKindDraft === 'none'}
          این ذره به جایی وصل نیست و فقط دستی یا از طریق افکت‌ها پخش می‌شه.
        {:else if !emitterTargetDraft}
          نوع اتصال «{EMITTER_KINDS.find((k) => k.id === emitterKindDraft)?.label}» انتخاب شده؛ از فهرست بالا هدف رو انتخاب کن.
        {:else}
          هدف انتخاب شده و اتصال آماده‌ست؛ پیش‌نمایش سه‌بعدی سمت چپ همین اتصال رو نشون می‌ده.
        {/if}
      </div>
      {#each issuesFor('emitterKind').concat(issuesFor('emitterTargetUuid')) as e (e.code + e.field + e.messageFa)}
        <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="particle-emitter-issue">
          <Icon name="warning" size={12} /> {e.messageFa}
        </div>
      {/each}
    </section>
  </div>
{/if}

<style>
  .particle-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-bottom: 10px;
  }
  .create-card {
    display: grid;
    gap: 8px;
    margin-top: 10px;
    padding: 10px;
    border: 1px dashed var(--border-strong);
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.02);
    text-align: right;
  }
  .particle-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 211, 138, 0.3);
    background: linear-gradient(180deg, rgba(255, 211, 138, 0.1), rgba(255, 211, 138, 0.02));
  }
  .p-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    background: rgba(255, 211, 138, 0.14);
    border: 1px solid rgba(255, 211, 138, 0.34);
    flex: 0 0 auto;
  }
  .particle-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .particle-pills {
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
    min-width: 0;
  }
  .two-col {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .frame-preview {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: radial-gradient(circle at 22% 50%, rgba(255, 180, 84, 0.12), rgba(3, 7, 12, 0.6));
  }
  .frame-strip {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .frame-chip {
    padding: 3px 7px;
    border-radius: 999px;
    border: 1px solid var(--border);
    font-size: 10px;
    color: var(--muted);
    background: rgba(5, 9, 15, 0.45);
    transition: background 150ms ease, color 150ms ease, border-color 150ms ease;
  }
  .frame-chip.active {
    color: #1b1005;
    background: var(--accent);
    border-color: rgba(255, 224, 170, 0.7);
    font-weight: 700;
  }
  .fallback-dot {
    width: 64px;
    height: 64px;
    border-radius: 50%;
  }
  .timing-note {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding: 7px 8px;
    border-radius: 9px;
    border: 1px solid rgba(255, 180, 84, 0.25);
    background: rgba(255, 180, 84, 0.06);
    color: #ffe0b5;
    font-size: 10.5px;
    line-height: 1.7;
  }
  .timing-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .color-row {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .color-pick {
    width: 30px;
    height: 30px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: transparent;
    padding: 2px;
    flex: 0 0 auto;
    cursor: pointer;
  }
  .color-swatch {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    border: 1px solid rgba(255, 255, 255, 0.35);
    flex: 0 0 auto;
  }
  .field-warning {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    color: #ffd38a;
    font-size: 11px;
    line-height: 1.6;
  }
  @media (max-width: 1100px) {
    .two-col {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
