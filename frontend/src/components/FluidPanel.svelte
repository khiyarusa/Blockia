<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type { FluidFieldUpdate, FluidNode, Node, ValidationIssue } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let colorDraft = $state('#3aa6e0');
  let viscosityDraft = $state(4);
  let framesDraft = $state(8);
  let frameTicksDraft = $state(2);
  let bucketDraft = $state('');
  let blockFormDraft = $state(true);
  let frame = $state(0);

  const VISCOSITY_PRESETS: { value: number; label: string; hint: string }[] = [
    { value: 2, label: 'رقیق', hint: 'پخش سریع و کشش کم؛ مناسب آب‌مانند.' },
    { value: 4, label: 'معمولی', hint: 'تعادل پخش و کشش؛ پیش‌فرض بیشتر مایع‌ها.' },
    { value: 7, label: 'غلیظ', hint: 'پخش آروم‌تر با افت بیشتر؛ مناسب روغن و شیره.' }
  ];

  const fluids = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'fluid' }> => n.kind === 'fluid')
  );
  const fluid = $derived.by<FluidNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'fluid') return sel;
    return fluids[0] ?? null;
  });
  const preview = $derived(fluid ? app.snapshot?.fluidPreview?.[fluid.uuid] ?? null : null);
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!fluid || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === fluid.uuid);
  });

  function syncFrom(f: FluidNode | null) {
    if (!f) return;
    untrack(() => {
      nameFaDraft = f.nameFa;
      nameEnDraft = f.nameEn;
      colorDraft = f.color;
      viscosityDraft = f.viscosity;
      framesDraft = f.frames;
      frameTicksDraft = f.frameTicks;
      bucketDraft = f.bucketItem;
      blockFormDraft = f.blockForm;
    });
  }

  $effect(() => {
    const uuid = fluid?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(fluid);
  });

  $effect(() => {
    const total = Math.max(1, preview?.frames ?? framesDraft);
    const ticks = Math.max(1, preview?.frameTicks ?? frameTicksDraft);
    const ms = Math.max(70, ticks * 55);
    const timer = setInterval(() => {
      frame = (frame + 1) % total;
    }, ms);
    return () => clearInterval(timer);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !fluid) return null;
    return {
      code: 'command.fluid',
      severity: 'error',
      nodeUuid: fluid.uuid,
      path: '',
      field: local.field ?? '',
      messageFa: local.message,
      technical: '',
      fix: null
    } as ValidationIssue;
  }

  function issuesFor(field: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field === field || i.field.startsWith(field + '['));
    const local = localIssue();
    if (
      local &&
      (local.field === field || local.field.startsWith(field + '[')) &&
      !out.some((i) => i.messageFa === local.messageFa)
    ) {
      out.push(local);
    }
    return out;
  }

  async function setField(update: FluidFieldUpdate) {
    if (!fluid) return;
    await app.runCommand({ cmd: 'SetFluidField', uuid: fluid.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn' | 'color' | 'bucketItem', value: string) {
    if (!fluid) return;
    const v = value.trim();
    if (v !== fluid[field]) await setField({ field, value: v } as FluidFieldUpdate);
  }

  async function commitNumber(field: 'viscosity' | 'frames' | 'frameTicks', raw: string) {
    if (!fluid) return;
    const parsed = Math.round(Number(raw));
    if (!Number.isFinite(parsed)) return;
    if (field === 'viscosity') viscosityDraft = parsed;
    else if (field === 'frames') framesDraft = parsed;
    else frameTicksDraft = parsed;
    if (parsed === fluid[field]) return;
    await setField({ field, value: parsed } as FluidFieldUpdate);
  }

  async function commitBlockForm(value: boolean) {
    blockFormDraft = value;
    if (fluid && value !== fluid.blockForm) {
      await setField({ field: 'blockForm', value });
    }
  }

  async function createFluid() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:fluid`;
    const outcome = await app.runCommand({
      cmd: 'CreateFluid',
      id,
      nameFa: newFa.trim() || 'مایع تازه',
      nameEn: newEn.trim() || 'New Fluid',
      color: null,
      viscosity: null
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن مایع نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'fluids');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeFluid() {
    if (!fluid) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: fluid.uuid });
    if (outcome) {
      app.notify('info', 'مایع حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = fluids.find((f) => f.uuid !== fluid.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
  const fluidPath = $derived(fluid ? fluid.id.split(':')[1] ?? fluid.id : 'fluid');
  const pascal = $derived(fluidPath.split(/[/_]/).map((s) => s.charAt(0).toUpperCase() + s.slice(1)).join(''));
  const fluidClass = $derived(pascal.endsWith('Fluid') ? pascal : `${pascal}Fluid`);
  const mainClass = $derived(
    modId
      .split(/[/_-]/)
      .map((s) => s.charAt(0).toUpperCase() + s.slice(1))
      .join('')
  );
  const bucketPath = $derived(
    fluid ? fluid.bucketItem.split(':')[1] ?? fluid.bucketItem : 'fluid_bucket'
  );
  const activeFrame = $derived.by(() => {
    const total = preview?.stillFrames.length ?? 0;
    if (total === 0) return 0;
    return frame % total;
  });
  const stillPixels = $derived(preview?.stillFrames[activeFrame] ?? []);
  const flowPixels = $derived(preview?.flowFrames[activeFrame] ?? []);
</script>

{#if !fluid}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="fluid" size={38} /></div>
      <h3>هنوز مایعی نساختی</h3>
      <p>
        مایع با بافت متحرک ثابت و جاری، رنگ، ویسکوزیته، سطل و بلوک مایع بساز. مایع توی دنیا واقعاً پخش می‌شه،
        با سطل برداشته و ریخته می‌شه و توی بازی به‌صورت لایهٔ نیمه‌شفاف دیده می‌شه.
      </p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-fluid">
        <Icon name="plus" size={14} /> مایع تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="fluid-create-card">
          <div class="two-col">
            <div class="field">
              <label for="new-fluid-fa">اسم فارسی</label>
              <input id="new-fluid-fa" class="input" bind:value={newFa} data-testid="new-fluid-fa" placeholder="آب اخگر" />
            </div>
            <div class="field">
              <label for="new-fluid-en">اسم انگلیسی</label>
              <input id="new-fluid-en" class="input ltr" bind:value={newEn} data-testid="new-fluid-en" placeholder="Ember Fluid" />
            </div>
          </div>
          <div class="field">
            <label for="new-fluid-id">شناسه</label>
            <input id="new-fluid-id" class="input ltr mono" bind:value={newId} data-testid="new-fluid-id" placeholder="firecraft:ember_fluid" />
          </div>
          {#if createError}
            <div class="field-error" data-testid="fluid-create-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createFluid} disabled={app.busy} data-testid="create-fluid-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="fluid-panel" data-testid="fluid-section">
    <header class="fluid-head">
      <div class="row">
        <span class="f-ico"><Icon name="fluid" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ مایع {fluid.nameFa || fluid.nameEn}</h3>
          <div class="ltr mono faint tiny">{fluid.id}</div>
        </div>
        <button class="btn small" onclick={() => (creating = !creating)} data-testid="fluid-new">
          <Icon name="plus" size={13} /> مایع تازه
        </button>
        <button class="icon-btn danger" onclick={removeFluid} aria-label="حذف مایع" data-testid="fluid-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="fluid-pills">
        <span class="pill accent">{preview?.viscosityLabelFa ?? `ویسکوزیته ${fa(viscosityDraft)}`}</span>
        <span class="pill">{preview?.animationLabelFa ?? `${fa(framesDraft)} فریم`}</span>
        <span class="pill ltr mono">{bucketDraft}</span>
      </div>
    </header>

    {#if creating}
      <div class="create-card" data-testid="fluid-create-card">
        <div class="two-col">
          <div class="field">
            <label for="new-fluid-fa">اسم فارسی</label>
            <input id="new-fluid-fa" class="input" bind:value={newFa} data-testid="new-fluid-fa" />
          </div>
          <div class="field">
            <label for="new-fluid-en">اسم انگلیسی</label>
            <input id="new-fluid-en" class="input ltr" bind:value={newEn} data-testid="new-fluid-en" />
          </div>
        </div>
        <div class="field">
          <label for="new-fluid-id">شناسه</label>
          <input id="new-fluid-id" class="input ltr mono" bind:value={newId} data-testid="new-fluid-id" />
        </div>
        {#if createError}
          <div class="field-error" data-testid="fluid-create-error"><Icon name="warning" size={12} /> {createError}</div>
        {/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createFluid} disabled={app.busy} data-testid="create-fluid-submit">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}

    {#if localIssue()}
      <div class="field-error" data-testid="fluid-command-error"><Icon name="warning" size={12} /> {localIssue()?.messageFa}</div>
    {/if}

    <section class="card" data-testid="fluid-preview-section">
      <div class="section-title">بافت متحرک ثابت و جاری</div>
      <div class="preview-box">
        <div
          class="anim-frame"
          data-testid="fluid-animation"
          data-frame={activeFrame}
          data-frames={preview?.frames ?? framesDraft}
        >
          <div class="anim-cell">
            <PixelSwatch pixels={stillPixels} size={16} display={92} radius={12} label="فریم ثابت مایع" />
            <span class="anim-cap">ثابت (still)</span>
          </div>
          <div class="anim-cell">
            <PixelSwatch pixels={flowPixels} size={32} display={92} radius={12} label="فریم جاری مایع" />
            <span class="anim-cap">جاری (flow)</span>
          </div>
        </div>
        <div class="grow">
          <div class="bucket-row">
            {#if preview}
              <PixelSwatch pixels={preview.bucketPixels} size={16} display={44} radius={10} label="آیکون سطل" />
            {/if}
            <div class="grow">
              <div class="color-line">
                <span class="color-chip" style:background={/^#[0-9a-fA-F]{6}$/.test(colorDraft) ? colorDraft : '#3aa6e0'}></span>
                <span class="ltr mono">{colorDraft}</span>
              </div>
              <div class="pill-row">
                <span class="pill">{preview?.viscosityLabelFa}</span>
                <span class="pill">{preview?.flowLabelFa}</span>
                <span class="pill">{preview?.bucketLabelFa}</span>
                <span class="pill">{preview?.blockLabelFa}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
      <div class="frame-note" data-testid="fluid-frame-note">
        <Icon name="info" size={13} />
        فریم {fa(activeFrame + 1)} از {fa(preview?.frames ?? framesDraft)} — {preview?.animationLabelFa}؛
        فریم‌ها به‌صورت نوار عمودی توی PNG ذخیره می‌شن و mcmeta سرعت پخش رو تعیین می‌کنه.
      </div>
    </section>

    <section class="card" data-testid="fluid-title-section">
      <div class="section-title">عنوان مایع</div>
      <div class="two-col">
        <div class="field">
          <label for="fluid-name-fa">اسم فارسی</label>
          <input
            id="fluid-name-fa"
            class="input"
            bind:value={nameFaDraft}
            onchange={() => commitText('nameFa', nameFaDraft)}
            data-testid="fluid-name-fa"
          />
          {#each issuesFor('nameFa') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="fluid-name-en">اسم انگلیسی</label>
          <input
            id="fluid-name-en"
            class="input ltr"
            bind:value={nameEnDraft}
            onchange={() => commitText('nameEn', nameEnDraft)}
            data-testid="fluid-name-en"
          />
        </div>
      </div>
    </section>

    <section class="card" data-testid="fluid-viscosity-section">
      <div class="section-title">رنگ و ویسکوزیته</div>
      <div class="two-col">
        <div class="field">
          <label for="fluid-color">رنگ مایع</label>
          <div class="color-row">
            <span class="color-dot" style:background={/^#[0-9a-fA-F]{6}$/.test(colorDraft) ? colorDraft : '#3aa6e0'}></span>
            <input
              id="fluid-color"
              class="input ltr mono"
              bind:value={colorDraft}
              onchange={() => commitText('color', colorDraft)}
              data-testid="fluid-color"
            />
          </div>
          {#each issuesFor('color') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="fluid-color-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="fluid-viscosity">ویسکوزیته (۱ تا ۱۰)</label>
          <input
            id="fluid-viscosity"
            class="input"
            type="number"
            min="1"
            max="10"
            bind:value={viscosityDraft}
            onchange={(e) => commitNumber('viscosity', (e.currentTarget as HTMLInputElement).value)}
            data-testid="fluid-viscosity"
          />
          {#each issuesFor('viscosity') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="fluid-viscosity-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="preset-row">
        {#each VISCOSITY_PRESETS as p (p.value)}
          <button
            class="preset-chip"
            class:active={viscosityDraft === p.value}
            onclick={() => commitNumber('viscosity', String(p.value))}
            data-testid={`fluid-viscosity-preset-${p.value}`}
            title={p.hint}
          >
            {p.label} ({fa(p.value)})
          </button>
        {/each}
      </div>
      <div class="pill-row">
        <span class="pill">{preview?.viscosityLabelFa}</span>
        <span class="pill">{preview?.flowLabelFa}</span>
      </div>
    </section>

    <section class="card" data-testid="fluid-animation-section">
      <div class="section-title">انیمیشن بافت</div>
      <div class="two-col">
        <div class="field">
          <label for="fluid-frames">تعداد فریم‌ها (۲ تا ۱۶)</label>
          <input
            id="fluid-frames"
            class="input"
            type="number"
            min="2"
            max="16"
            bind:value={framesDraft}
            onchange={(e) => commitNumber('frames', (e.currentTarget as HTMLInputElement).value)}
            data-testid="fluid-frames"
          />
          {#each issuesFor('frames') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="fluid-frames-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="fluid-frame-ticks">مدت هر فریم (تیک، ۱ تا ۱۰)</label>
          <input
            id="fluid-frame-ticks"
            class="input"
            type="number"
            min="1"
            max="10"
            bind:value={frameTicksDraft}
            onchange={(e) => commitNumber('frameTicks', (e.currentTarget as HTMLInputElement).value)}
            data-testid="fluid-frame-ticks"
          />
          {#each issuesFor('frameTicks') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="fluid-frame-ticks-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="path-chip ltr mono" data-testid="fluid-frame-paths">
        {preview?.stillTexturePath} · {preview?.flowTexturePath}
      </div>
    </section>

    <section class="card" data-testid="fluid-bucket-section">
      <div class="section-title">سطل و حالت بلوک</div>
      <div class="field">
        <label for="fluid-bucket-item">آیتم سطل</label>
        <input
          id="fluid-bucket-item"
          class="input ltr mono"
          bind:value={bucketDraft}
          onchange={() => commitText('bucketItem', bucketDraft)}
          data-testid="fluid-bucket-item"
        />
        <span class="hint">سطل خودکار ساخته می‌شه؛ با پیالهٔ خالی از منبع پر می‌شه و توی دیسپنسر هم کار می‌کنه.</span>
        {#each issuesFor('bucketItem') as e (e.code + e.messageFa)}
          <div class="field-error" data-testid="fluid-bucket-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
        {/each}
      </div>
      <div class="field">
        <label>حالت بلوک مایع</label>
        <button
          class="toggle"
          class:on={blockFormDraft}
          role="switch"
          aria-checked={blockFormDraft}
          onclick={() => commitBlockForm(!blockFormDraft)}
          data-testid="fluid-block-form"
        >
          <span class="knob"></span>
          {blockFormDraft ? 'بلوک مایع روشن' : 'بلوک مایع خاموش'}
        </button>
        <span class="hint">برای گذاشتن مایع توی دنیا و کار کردن سطل لازمه روشن باشه.</span>
        {#each issuesFor('blockForm') as e (e.code + e.messageFa)}
          <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="fluid-block-form-issue">
            <Icon name="warning" size={12} /> {e.messageFa}
          </div>
        {/each}
      </div>
    </section>

    <section class="card sync-card" data-testid="fluid-limits">
      <div class="section-title">این مرحله چی می‌سازه و چی نمی‌سازه</div>
      <ul class="limits-list">
        {#each preview?.limitsFa ?? [] as limit (limit)}
          <li>{limit}</li>
        {/each}
      </ul>
      <p data-testid="fluid-sync-note">
        <strong>سرور</strong> منبع، پخش، برخورد و سطل رو با موتور FlowingFluid اجرا می‌کنه. <strong>بازیکن</strong> بافت
        ثابت و جاری رو با FluidRenderingRegistry روی لایهٔ نیمه‌شفاف (translucent) نشون می‌ده و انیمیشن با mcmeta
        جلو می‌ره.
      </p>
    </section>

    <section class="card" data-testid="fluid-export-section">
      <div class="section-title">فایل‌های خروجی این مایع</div>
      <div class="file-list">
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/block/{fluidClass}.java</code>
        {#if blockFormDraft}
          <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/block/{fluidClass}Block.java</code>
          <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/registry/ModFluidBlocks.java</code>
        {/if}
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/registry/ModFluids.java</code>
        <code class="file-chip ltr mono">assets/{modId}/textures/block/{fluidPath}_still.png + .png.mcmeta</code>
        <code class="file-chip ltr mono">assets/{modId}/textures/block/{fluidPath}_flow.png + .png.mcmeta</code>
        {#if blockFormDraft}
          <code class="file-chip ltr mono">assets/{modId}/blockstates/{fluidPath}.json</code>
          <code class="file-chip ltr mono">assets/{modId}/models/block/{fluidPath}.json</code>
        {/if}
        <code class="file-chip ltr mono">assets/{modId}/models/item/{bucketPath}.json</code>
        <code class="file-chip ltr mono">assets/{modId}/textures/item/{bucketPath}.png</code>
        <code class="file-chip ltr mono">src/client/java/com/blockia/{modId}/client/{mainClass}Client.java</code>
      </div>
    </section>
  </div>
{/if}

<style>
  .fluid-panel {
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
  .fluid-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(110, 208, 255, 0.34);
    background: linear-gradient(180deg, rgba(110, 208, 255, 0.13), rgba(110, 208, 255, 0.02));
  }
  .fluid-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .f-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    background: rgba(110, 208, 255, 0.16);
    border: 1px solid rgba(110, 208, 255, 0.42);
    flex: 0 0 auto;
  }
  .fluid-pills,
  .pill-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    width: 100%;
    min-width: 0;
  }
  .fluid-panel .pill {
    white-space: normal;
    max-width: 100%;
    line-height: 1.55;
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
  .preview-box {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 9px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(110, 208, 255, 0.26);
    background: radial-gradient(circle at 15% 40%, rgba(110, 208, 255, 0.15), rgba(3, 7, 12, 0.64));
  }
  .anim-frame {
    display: flex;
    justify-content: center;
    gap: 12px;
    flex: 0 0 auto;
  }
  .anim-cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }
  .anim-cap {
    font-size: 9px;
    color: var(--muted);
    white-space: nowrap;
  }
  .bucket-row {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
  }
  .bucket-row .grow {
    min-width: 0;
  }
  .color-line {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    margin-bottom: 6px;
  }
  .color-chip {
    width: 18px;
    height: 18px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    display: inline-block;
  }
  .frame-note {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding: 7px 8px;
    border-radius: 9px;
    border: 1px solid rgba(110, 208, 255, 0.24);
    background: rgba(110, 208, 255, 0.06);
    color: #d2f0ff;
    font-size: 10.5px;
    line-height: 1.7;
  }
  .color-row {
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .color-dot {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    border: 1px solid var(--border-strong);
    flex: 0 0 auto;
  }
  .preset-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .preset-chip {
    padding: 4px 9px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: rgba(5, 9, 15, 0.5);
    color: var(--muted);
    font-size: 10.5px;
    cursor: pointer;
  }
  .preset-chip.active {
    color: #062033;
    background: #8fd8ff;
    border-color: rgba(210, 240, 255, 0.75);
    font-weight: 700;
  }
  .path-chip {
    padding: 4px 7px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.45);
    color: #d8e2f0;
    font-size: 9.5px;
    overflow-wrap: anywhere;
  }
  .toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: rgba(5, 9, 15, 0.55);
    color: var(--muted);
    font-size: 11px;
    cursor: pointer;
    align-self: flex-start;
  }
  .toggle .knob {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #6d7484;
  }
  .toggle.on {
    color: #062033;
    background: #8fd8ff;
    border-color: rgba(210, 240, 255, 0.7);
    font-weight: 700;
  }
  .toggle.on .knob {
    background: #062033;
  }
  .field-warning {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    color: #ffd38a;
    font-size: 11px;
    line-height: 1.6;
  }
  .limits-list {
    margin: 0;
    padding: 0 0 0 16px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 10.5px;
    line-height: 1.75;
    color: #d6e9f7;
  }
  .sync-card p {
    margin: 0;
    font-size: 11px;
    line-height: 1.9;
    color: var(--muted);
  }
  .sync-card strong {
    color: #cfe9ff;
  }
  .file-list {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    min-width: 0;
  }
  .file-chip {
    padding: 3px 7px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.45);
    color: #d8e2f0;
    font-size: 9.5px;
    max-width: 100%;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }
  @media (max-width: 1100px) {
    .two-col {
      grid-template-columns: minmax(0, 1fr);
    }
    .preview-box {
      flex-direction: column;
    }
  }
</style>
