<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    MachineFieldUpdate,
    MachineNode,
    MachinePreset,
    MachineProcess,
    MachineRedstoneMode,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  const PRESETS: { id: MachinePreset; label: string; hint: string }[] = [
    { id: 'furnace', label: 'کوره (تبدیل با سوخت)', hint: 'ورودی + سوخت → خروجی؛ مثل کورهٔ بازی.' },
    { id: 'crusher', label: 'خردکن (آسیاب با سوخت)', hint: 'مثل کوره ولی برای خرد کردن سنگ و آیتم‌ها.' },
    { id: 'chest', label: 'صندوق (فقط ذخیره‌سازی)', hint: '۲۷ خانه برای نگه‌داری آیتم، بدون پردازش.' },
    { id: 'tank', label: 'مخزن (پردازش بدون سوخت)', hint: 'دو خانه ورودی/خروجی که بدون سوخت پردازش می‌کنن.' }
  ];
  const REDSTONE_MODES: { id: MachineRedstoneMode; label: string }[] = [
    { id: 'ignored', label: 'به سیگنال ردستون کاری نداره' },
    { id: 'requires_signal', label: 'فقط با سیگنال ردستون کار کنه' },
    { id: 'inverted', label: 'فقط وقتی سیگنال ردستون قطعه کار کنه' }
  ];
  const PROCESS_SUGGESTIONS: { input: string; output: string; ticks: number }[] = [
    { input: 'minecraft:raw_iron', output: 'minecraft:iron_ingot', ticks: 100 },
    { input: 'minecraft:cobblestone', output: 'minecraft:gravel', ticks: 80 },
    { input: 'minecraft:raw_gold', output: 'minecraft:gold_ingot', ticks: 120 },
    { input: 'minecraft:raw_copper', output: 'minecraft:copper_ingot', ticks: 90 },
    { input: 'minecraft:sand', output: 'minecraft:glass', ticks: 60 },
    { input: 'minecraft:wheat', output: 'minecraft:bread', ticks: 70 }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newPreset = $state<MachinePreset>('furnace');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let presetDraft = $state<MachinePreset>('furnace');
  let slotCountDraft = $state(3);
  let inputSlotDraft = $state(0);
  let fuelSlotDraft = $state<number | null>(1);
  let outputSlotDraft = $state(2);
  let processesDraft = $state<MachineProcess[]>([]);
  let fuelItemDraft = $state('');
  let fuelTicksDraft = $state(200);
  let redstoneDraft = $state<MachineRedstoneMode>('ignored');
  let comparatorDraft = $state(true);
  let persistenceDraft = $state(true);
  let guiRefDraft = $state('');

  const machines = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'machine' }> => n.kind === 'machine')
  );
  const machine = $derived.by<MachineNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'machine') return sel;
    return machines[0] ?? null;
  });
  const preview = $derived(machine ? app.snapshot?.machinePreview?.[machine.uuid] ?? null : null);
  const guis = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'gui_screen' }> => n.kind === 'gui_screen')
  );
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!machine || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === machine.uuid);
  });
  const hasFuel = $derived(presetDraft === 'furnace' || presetDraft === 'crusher');
  const isChest = $derived(presetDraft === 'chest');

  function syncFrom(m: MachineNode | null) {
    if (!m) return;
    untrack(() => {
      nameFaDraft = m.nameFa;
      nameEnDraft = m.nameEn;
      presetDraft = m.preset;
      slotCountDraft = m.slotCount;
      inputSlotDraft = m.inputSlot;
      fuelSlotDraft = m.fuelSlot;
      outputSlotDraft = m.outputSlot;
      processesDraft = m.processes.map((p) => ({ ...p }));
      fuelItemDraft = m.fuelItem;
      fuelTicksDraft = m.fuelBurnTicks;
      redstoneDraft = m.redstoneMode;
      comparatorDraft = m.comparator;
      persistenceDraft = m.persistence;
      guiRefDraft = m.guiRef ?? '';
    });
  }

  $effect(() => {
    const uuid = machine?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(machine);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !machine) return null;
    return {
      code: 'command.machine',
      severity: 'error',
      nodeUuid: machine.uuid,
      path: '',
      field: local.field ?? '',
      messageFa: local.message,
      technical: '',
      fix: null
    } as ValidationIssue;
  }

  function issuesFor(field: string): ValidationIssue[] {
    const out = issues.filter(
      (i) => i.field === field || i.field.startsWith(field + '[') || i.field.startsWith(field + '.')
    );
    const local = localIssue();
    if (
      local &&
      (local.field === field || local.field.startsWith(field + '[') || local.field.startsWith(field + '.')) &&
      !out.some((i) => i.messageFa === local.messageFa)
    ) {
      out.push(local);
    }
    return out;
  }

  async function setField(update: MachineFieldUpdate) {
    if (!machine) return;
    await app.runCommand({ cmd: 'SetMachineField', uuid: machine.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn' | 'fuelItem', value: string) {
    if (!machine) return;
    const v = value.trim();
    if (v !== machine[field]) await setField({ field, value: v } as MachineFieldUpdate);
  }

  async function commitNumber(
    field: 'slotCount' | 'inputSlot' | 'fuelBurnTicks' | 'outputSlot',
    raw: string
  ) {
    if (!machine) return;
    const parsed = Math.round(Number(raw));
    if (!Number.isFinite(parsed)) return;
    if (parsed === machine[field]) return;
    if (field === 'slotCount') slotCountDraft = parsed;
    else if (field === 'inputSlot') inputSlotDraft = parsed;
    else if (field === 'outputSlot') outputSlotDraft = parsed;
    else fuelTicksDraft = parsed;
    await setField({ field, value: parsed } as MachineFieldUpdate);
  }

  async function commitFuelSlot(raw: string) {
    if (!machine) return;
    const next = raw.trim() === '' ? null : Math.round(Number(raw));
    if (next !== null && !Number.isFinite(next)) return;
    fuelSlotDraft = next;
    if (next !== machine.fuelSlot) await setField({ field: 'fuelSlot', value: next });
  }

  async function commitPreset(value: string) {
    if (!machine) return;
    const preset = value as MachinePreset;
    presetDraft = preset;
    if (preset !== machine.preset) await setField({ field: 'preset', value: preset });
  }

  async function commitRedstone(value: string) {
    if (!machine) return;
    const mode = value as MachineRedstoneMode;
    redstoneDraft = mode;
    if (mode !== machine.redstoneMode) await setField({ field: 'redstoneMode', value: mode });
  }

  async function commitComparator(value: boolean) {
    comparatorDraft = value;
    if (machine && value !== machine.comparator) await setField({ field: 'comparator', value });
  }

  async function commitPersistence(value: boolean) {
    persistenceDraft = value;
    if (machine && value !== machine.persistence) await setField({ field: 'persistence', value });
  }

  async function commitGuiRef(value: string) {
    guiRefDraft = value;
    const next = value || null;
    if (machine && next !== machine.guiRef) await setField({ field: 'guiRef', value: next });
  }

  async function commitProcesses(next: MachineProcess[]) {
    if (!machine) return;
    processesDraft = next.map((p) => ({ ...p }));
    await setField({ field: 'processes', value: next });
  }

  async function updateProcess(index: number, key: keyof MachineProcess, raw: string) {
    const next = processesDraft.map((p) => ({ ...p }));
    if (key === 'inputItem' || key === 'outputItem') {
      const v = raw.trim();
      if (next[index][key] === v) return;
      next[index][key] = v;
    } else {
      const v = Math.max(0, Math.round(Number(raw)));
      if (!Number.isFinite(v) || next[index][key] === v) return;
      next[index][key] = v;
    }
    await commitProcesses(next);
  }

  async function addProcess() {
    const existing = new Set(processesDraft.map((p) => p.inputItem));
    const pick =
      PROCESS_SUGGESTIONS.find((s) => !existing.has(s.input)) ?? {
        input: 'minecraft:iron_ore',
        output: 'minecraft:iron_ingot',
        ticks: 100
      };
    await commitProcesses([
      ...processesDraft,
      {
        inputItem: pick.input,
        inputCount: 1,
        outputItem: pick.output,
        outputCount: 1,
        processTicks: pick.ticks
      }
    ]);
  }

  async function removeProcess(index: number) {
    await commitProcesses(processesDraft.filter((_, i) => i !== index));
  }

  async function createMachine() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:machine`;
    const outcome = await app.runCommand({
      cmd: 'CreateMachine',
      id,
      nameFa: newFa.trim() || 'ماشین تازه',
      nameEn: newEn.trim() || 'New Machine',
      preset: newPreset
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن ماشین نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'machines');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeMachine() {
    if (!machine) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: machine.uuid });
    if (outcome) {
      app.notify('info', 'ماشین حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = machines.find((m) => m.uuid !== machine.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
  const machinePath = $derived(machine ? machine.id.split(':')[1] ?? machine.id : 'machine');
  const pascal = $derived(machinePath.split(/[/_]/).map((s) => s.charAt(0).toUpperCase() + s.slice(1)).join(''));
  const guiBackgroundPath = $derived.by(() => {
    if (!machine?.guiRef) return machinePath;
    const g = app.node(machine.guiRef);
    if (g && g.kind === 'gui_screen') return g.id.split(':')[1] ?? machinePath;
    return machinePath;
  });
</script>

{#if !machine}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="machine" size={38} /></div>
      <h3>هنوز ماشینی نساختی</h3>
      <p>
        کوره، خردکن، صندوق یا مخزن بساز: خانه‌ها، دستور پردازش، سوخت، حالت ردستون، مقایسه‌گر، ذخیره‌سازی و صفحهٔ
        رابط رو تنظیم کن. ماشین روی سرور واقعاً آیتم پردازش می‌کنه و با هاپر کار می‌کنه.
      </p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-machine">
        <Icon name="plus" size={14} /> ماشین تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="machine-create-card">
          <div class="field">
            <label for="new-machine-preset">نوع ماشین</label>
            <select id="new-machine-preset" class="select" bind:value={newPreset} data-testid="new-machine-preset">
              {#each PRESETS as p (p.id)}<option value={p.id}>{p.label}</option>{/each}
            </select>
            <span class="hint">{PRESETS.find((p) => p.id === newPreset)?.hint}</span>
          </div>
          <div class="two-col">
            <div class="field">
              <label for="new-machine-fa">اسم فارسی</label>
              <input id="new-machine-fa" class="input" bind:value={newFa} data-testid="new-machine-fa" placeholder="کورهٔ اخگر" />
            </div>
            <div class="field">
              <label for="new-machine-en">اسم انگلیسی</label>
              <input id="new-machine-en" class="input ltr" bind:value={newEn} data-testid="new-machine-en" placeholder="Ember Furnace" />
            </div>
          </div>
          <div class="field">
            <label for="new-machine-id">شناسه</label>
            <input id="new-machine-id" class="input ltr mono" bind:value={newId} data-testid="new-machine-id" placeholder="firecraft:ember_furnace" />
          </div>
          {#if createError}
            <div class="field-error" data-testid="machine-create-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createMachine} disabled={app.busy} data-testid="create-machine-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="machine-panel" data-testid="machine-section">
    <header class="machine-head">
      <div class="row">
        <span class="m-ico"><Icon name="machine" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ ماشین {machine.nameFa || machine.nameEn}</h3>
          <div class="ltr mono faint tiny">{machine.id}</div>
        </div>
        <button class="btn small" onclick={() => (creating = !creating)} data-testid="machine-new">
          <Icon name="plus" size={13} /> ماشین تازه
        </button>
        <button class="icon-btn danger" onclick={removeMachine} aria-label="حذف ماشین" data-testid="machine-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="machine-pills">
        <span class="pill accent">{PRESETS.find((p) => p.id === presetDraft)?.label}</span>
        <span class="pill">{fa(slotCountDraft)} خانه</span>
        <span class="pill">{fa(processesDraft.length)} دستور پردازش</span>
        <span class="pill">{guiRefDraft ? guiRefDraft : 'بدون صفحهٔ رابط'}</span>
      </div>
    </header>

    {#if creating}
      <div class="create-card" data-testid="machine-create-card">
        <div class="field">
          <label for="new-machine-preset">نوع ماشین</label>
          <select id="new-machine-preset" class="select" bind:value={newPreset} data-testid="new-machine-preset">
            {#each PRESETS as p (p.id)}<option value={p.id}>{p.label}</option>{/each}
          </select>
        </div>
        <div class="two-col">
          <div class="field">
            <label for="new-machine-fa">اسم فارسی</label>
            <input id="new-machine-fa" class="input" bind:value={newFa} data-testid="new-machine-fa" />
          </div>
          <div class="field">
            <label for="new-machine-en">اسم انگلیسی</label>
            <input id="new-machine-en" class="input ltr" bind:value={newEn} data-testid="new-machine-en" />
          </div>
        </div>
        <div class="field">
          <label for="new-machine-id">شناسه</label>
          <input id="new-machine-id" class="input ltr mono" bind:value={newId} data-testid="new-machine-id" />
        </div>
        {#if createError}
          <div class="field-error" data-testid="machine-create-error"><Icon name="warning" size={12} /> {createError}</div>
        {/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createMachine} disabled={app.busy} data-testid="create-machine-submit">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}

    {#if localIssue()}
      <div class="field-error" data-testid="machine-command-error"><Icon name="warning" size={12} /> {localIssue()?.messageFa}</div>
    {/if}

    <section class="card" data-testid="machine-preview-section">
      <div class="section-title">نمای ماشین و خانه‌ها</div>
      <div class="preview-box">
        {#if preview}
          <PixelSwatch pixels={preview.texturePixels} size={16} display={64} radius={12} label="بافت ماشین" />
        {/if}
        <div class="grow">
          <div class="preset-title">{preview?.presetLabelFa ?? PRESETS.find((p) => p.id === presetDraft)?.label}</div>
          <div class="slot-row">
            {#each preview?.slots ?? [] as slot (slot.index)}
              <span
                class="slot-chip"
                class:input={slot.roleFa === 'ورودی'}
                class:fuel={slot.roleFa === 'سوخت'}
                class:output={slot.roleFa === 'خروجی'}
                data-testid="machine-slot-box"
                data-slot-index={slot.index}
                data-role={slot.roleFa}
              >
                <strong>{fa(slot.index)}</strong>
                <small>{slot.roleFa}</small>
              </span>
            {/each}
          </div>
          <div class="pill-row">
            <span class="pill">{preview?.fuelLabelFa}</span>
            <span class="pill">{preview?.redstoneLabelFa}</span>
            <span class="pill">{preview?.comparatorLabelFa}</span>
            <span class="pill">{preview?.persistenceLabelFa}</span>
          </div>
          <div class="pill-row">
            <span class="pill">صفحهٔ رابط: {preview?.guiLabelFa}</span>
          </div>
        </div>
      </div>
      <div class="timing-note" data-testid="machine-comparator-note">
        <Icon name="info" size={13} />
        {preview?.comparatorFormulaFa}
      </div>
      {#if preview && preview.processes.length > 0}
        <div class="process-list" data-testid="machine-process-preview">
          {#each preview.processes as p (p.labelFa)}
            <span class="pill">{p.labelFa}</span>
          {/each}
        </div>
      {/if}
    </section>

    <section class="card" data-testid="machine-title-section">
      <div class="section-title">عنوان ماشین</div>
      <div class="two-col">
        <div class="field">
          <label for="machine-name-fa">اسم فارسی</label>
          <input
            id="machine-name-fa"
            class="input"
            bind:value={nameFaDraft}
            onchange={() => commitText('nameFa', nameFaDraft)}
            data-testid="machine-name-fa"
          />
          {#each issuesFor('nameFa') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="machine-name-en">اسم انگلیسی</label>
          <input
            id="machine-name-en"
            class="input ltr"
            bind:value={nameEnDraft}
            onchange={() => commitText('nameEn', nameEnDraft)}
            data-testid="machine-name-en"
          />
        </div>
      </div>
    </section>

    <section class="card" data-testid="machine-layout-section">
      <div class="section-title">نوع، خانه‌ها و سوخت</div>
      <div class="field">
        <label for="machine-preset">نوع ماشین</label>
        <select
          id="machine-preset"
          class="select"
          value={presetDraft}
          onchange={(e) => commitPreset((e.currentTarget as HTMLSelectElement).value)}
          data-testid="machine-preset"
        >
          {#each PRESETS as p (p.id)}<option value={p.id}>{p.label}</option>{/each}
        </select>
        <span class="hint">
          {PRESETS.find((p) => p.id === presetDraft)?.hint} عوض کردن نوع، خانه‌ها و دستورهای پیش‌فرض رو از نو می‌سازه.
        </span>
        {#each issuesFor('preset') as e (e.code + e.messageFa)}
          <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
        {/each}
      </div>
      <div class="two-col">
        <div class="field">
          <label for="machine-slot-count">تعداد خانه‌ها (۲ تا ۲۷)</label>
          <input
            id="machine-slot-count"
            class="input"
            type="number"
            min="2"
            max="27"
            bind:value={slotCountDraft}
            onchange={(e) => commitNumber('slotCount', (e.currentTarget as HTMLInputElement).value)}
            data-testid="machine-slot-count"
          />
          {#each issuesFor('slotCount') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="machine-slot-count-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="machine-input-slot">شمارهٔ خانهٔ ورودی</label>
          <input
            id="machine-input-slot"
            class="input"
            type="number"
            min="0"
            bind:value={inputSlotDraft}
            onchange={(e) => commitNumber('inputSlot', (e.currentTarget as HTMLInputElement).value)}
            data-testid="machine-input-slot"
          />
          {#each issuesFor('inputSlot') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="machine-input-slot-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="machine-output-slot">شمارهٔ خانهٔ خروجی</label>
          <input
            id="machine-output-slot"
            class="input"
            type="number"
            min="0"
            bind:value={outputSlotDraft}
            onchange={(e) => commitNumber('outputSlot', (e.currentTarget as HTMLInputElement).value)}
            data-testid="machine-output-slot"
          />
          {#each issuesFor('outputSlot') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="machine-output-slot-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="machine-fuel-slot">شمارهٔ خانهٔ سوخت (خالی = بدون سوخت)</label>
          <input
            id="machine-fuel-slot"
            class="input"
            type="number"
            min="0"
            value={fuelSlotDraft ?? ''}
            onchange={(e) => commitFuelSlot((e.currentTarget as HTMLInputElement).value)}
            data-testid="machine-fuel-slot"
          />
          {#each issuesFor('fuelSlot') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="machine-fuel-slot-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      {#if hasFuel}
        <div class="two-col">
          <div class="field">
            <label for="machine-fuel-item">آیتم سوخت</label>
            <input
              id="machine-fuel-item"
              class="input ltr mono"
              bind:value={fuelItemDraft}
              onchange={() => commitText('fuelItem', fuelItemDraft)}
              data-testid="machine-fuel-item"
            />
            {#each issuesFor('fuelItem') as e (e.code + e.messageFa)}
              <div class="field-error" data-testid="machine-fuel-item-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
          <div class="field">
            <label for="machine-fuel-ticks">مدت سوختن هر دانه (تیک)</label>
            <input
              id="machine-fuel-ticks"
              class="input"
              type="number"
              min="1"
              max="2000"
              bind:value={fuelTicksDraft}
              onchange={(e) => commitNumber('fuelBurnTicks', (e.currentTarget as HTMLInputElement).value)}
              data-testid="machine-fuel-ticks"
            />
            {#each issuesFor('fuelBurnTicks') as e (e.code + e.messageFa)}
              <div class="field-error" data-testid="machine-fuel-ticks-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
        </div>
      {:else}
        <div class="timing-note">
          <Icon name="info" size={13} />
          {isChest ? 'صندوق سوخت و پردازش نداره؛ فقط ۲۷ خانه برای نگه‌داری آیتم داره.' : 'مخزن بدون سوخت کار می‌کنه؛ فقط آیتم ورودی لازم داره.'}
        </div>
      {/if}
      {#each issuesFor('slotOverlap').concat(issuesFor('fuelSlot')).concat(issuesFor('inputSlot')).concat(issuesFor('outputSlot')) as e (e.code + e.field + e.messageFa)}
        <div class="field-error" data-testid="machine-slot-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
    </section>

    <section class="card" data-testid="machine-process-section">
      <div class="section-row">
        <div>
          <div class="section-title">دستورهای پردازش</div>
          <span class="hint">هر دستور می‌گه چه آیتمی با چه تعدادی و در چند تیک به چه آیتمی تبدیل بشه.</span>
        </div>
        <button class="btn small" onclick={addProcess} disabled={isChest} data-testid="machine-process-add">
          <Icon name="plus" size={12} /> دستور
        </button>
      </div>
      {#if processesDraft.length === 0}
        <div class="timing-note" data-testid="machine-process-empty">
          <Icon name="info" size={13} />
          {isChest ? 'صندوق دستور پردازش نمی‌گیره.' : 'هنوز دستور پردازشی نداری؛ آیتم ورودی تبدیل نمی‌شه.'}
        </div>
      {/if}
      {#each processesDraft as p, i (i)}
        <div class="process-row" data-testid="machine-process-row">
          <span class="rule-num">{fa(i + 1)}</span>
          <div class="process-fields">
            <label class="mini-field">
              <span>آیتم ورودی</span>
              <input
                class="input ltr mono"
                value={p.inputItem}
                onchange={(e) => updateProcess(i, 'inputItem', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`machine-process-${i}-input`}
              />
            </label>
            <label class="mini-field">
              <span>تعداد</span>
              <input
                class="input"
                type="number"
                min="1"
                max="64"
                value={p.inputCount}
                onchange={(e) => updateProcess(i, 'inputCount', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`machine-process-${i}-input-count`}
              />
            </label>
            <span class="rule-arrow">→</span>
            <label class="mini-field">
              <span>آیتم خروجی</span>
              <input
                class="input ltr mono"
                value={p.outputItem}
                onchange={(e) => updateProcess(i, 'outputItem', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`machine-process-${i}-output`}
              />
            </label>
            <label class="mini-field">
              <span>تعداد</span>
              <input
                class="input"
                type="number"
                min="1"
                max="64"
                value={p.outputCount}
                onchange={(e) => updateProcess(i, 'outputCount', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`machine-process-${i}-output-count`}
              />
            </label>
            <label class="mini-field">
              <span>مدت (تیک)</span>
              <input
                class="input"
                type="number"
                min="5"
                max="1200"
                value={p.processTicks}
                onchange={(e) => updateProcess(i, 'processTicks', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`machine-process-${i}-ticks`}
              />
            </label>
          </div>
          <button class="icon-btn danger small-ico" onclick={() => removeProcess(i)} aria-label="حذف دستور" data-testid={`machine-process-remove-${i}`}>
            <Icon name="trash" size={12} />
          </button>
        </div>
      {/each}
      {#each issuesFor('processes') as e (e.code + e.field + e.messageFa)}
        <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="machine-process-issue">
          <Icon name="warning" size={12} /> {e.messageFa}
        </div>
      {/each}
    </section>

    <section class="card" data-testid="machine-options-section">
      <div class="section-title">ردستون، مقایسه‌گر، ذخیره‌سازی و صفحهٔ رابط</div>
      <div class="field">
        <label for="machine-redstone-mode">حالت سیگنال ردستون</label>
        <select
          id="machine-redstone-mode"
          class="select"
          value={redstoneDraft}
          onchange={(e) => commitRedstone((e.currentTarget as HTMLSelectElement).value)}
          data-testid="machine-redstone-mode"
        >
          {#each REDSTONE_MODES as m (m.id)}<option value={m.id}>{m.label}</option>{/each}
        </select>
      </div>
      <div class="two-col">
        <div class="field">
          <label>سیگنال مقایسه‌گر</label>
          <button
            class="toggle"
            class:on={comparatorDraft}
            role="switch"
            aria-checked={comparatorDraft}
            onclick={() => commitComparator(!comparatorDraft)}
            data-testid="machine-comparator"
          >
            <span class="knob"></span>
            {comparatorDraft ? 'مقایسه‌گر روشن' : 'مقایسه‌گر خاموش'}
          </button>
          <span class="hint">ردستون کنار ماشین سیگنال ۰ تا ۱۵ رو از پرشدگی خانه‌ها می‌خونه.</span>
        </div>
        <div class="field">
          <label>ذخیره‌سازی محتویات</label>
          <button
            class="toggle"
            class:on={persistenceDraft}
            role="switch"
            aria-checked={persistenceDraft}
            onclick={() => commitPersistence(!persistenceDraft)}
            data-testid="machine-persistence"
          >
            <span class="knob"></span>
            {persistenceDraft ? 'ذخیره‌سازی روشن' : 'ذخیره‌سازی خاموش'}
          </button>
          <span class="hint">با روشن بودن، آیتم‌ها، پیشرفت و سوخت بعد از بستن و باز شدن دنیا می‌مونن.</span>
        </div>
      </div>
      <div class="field">
        <label for="machine-gui-ref">صفحهٔ رابط (GUI)</label>
        <select
          id="machine-gui-ref"
          class="select"
          value={guiRefDraft}
          onchange={(e) => commitGuiRef((e.currentTarget as HTMLSelectElement).value)}
          data-testid="machine-gui-ref"
        >
          <option value="">بدون صفحهٔ رابط</option>
          {#each guis as g (g.uuid)}
            <option value={g.uuid}>{g.nameFa || g.nameEn} — {g.cols}×{g.rows} ({fa(g.slots.length)} خانه)</option>
          {/each}
        </select>
        <span class="hint">تعداد خانه‌های صفحهٔ رابط باید با تعداد خانه‌های ماشین یکی باشه؛ وگرنه خطای فارسی می‌گیره.</span>
        {#each issuesFor('guiRef') as e (e.code + e.messageFa)}
          <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="machine-gui-issue">
            <Icon name="warning" size={12} /> {e.messageFa}
          </div>
        {/each}
      </div>
    </section>

    <section class="card sync-card" data-testid="machine-sync-note">
      <div class="section-title">پردازش سمت سرور، نمایش سمت بازیکن</div>
      <p>
        <strong>سرور</strong> خانه‌ها، سوخت، پیشرفت پردازش، سیگنال مقایسه‌گر و ذخیره‌سازی توی دنیا رو نگه می‌داره و هر
        تیک فقط وقتی کار واقعی هست جلو می‌ره. <strong>بازیکن</strong> فقط صفحهٔ رابط رو با همان پس‌زمینهٔ GUI می‌بینه.
        هاپر هم از پایین خروجی رو می‌کشه و از بالا یا پهلو ورودی/سوخت رو می‌ریزه.
      </p>
    </section>

    <section class="card" data-testid="machine-export-section">
      <div class="section-title">فایل‌های خروجی این ماشین</div>
      <div class="file-list">
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/block/{pascal}Block.java</code>
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/blockentity/{pascal}BlockEntity.java</code>
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/menu/{pascal}Menu.java</code>
        <code class="file-chip ltr mono">src/client/java/com/blockia/{modId}/client/{pascal}Screen.java</code>
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/registry/ModMachines.java</code>
        <code class="file-chip ltr mono">assets/{modId}/textures/block/{machinePath}.png</code>
        <code class="file-chip ltr mono">assets/{modId}/textures/gui/{guiBackgroundPath}.png</code>
        <code class="file-chip ltr mono">data/{modId}/loot_table/blocks/{machinePath}.json</code>
      </div>
    </section>
  </div>
{/if}

<style>
  .machine-panel {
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
  .machine-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 211, 138, 0.3);
    background: linear-gradient(180deg, rgba(255, 211, 138, 0.1), rgba(255, 211, 138, 0.02));
  }
  .machine-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .m-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    background: rgba(255, 211, 138, 0.14);
    border: 1px solid rgba(255, 211, 138, 0.34);
    flex: 0 0 auto;
  }
  .machine-pills,
  .pill-row {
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
  .section-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }
  .two-col {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .preview-box {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 211, 138, 0.25);
    background: radial-gradient(circle at 15% 40%, rgba(255, 180, 84, 0.14), rgba(3, 7, 12, 0.62));
  }
  .preset-title {
    font-size: 12.5px;
    font-weight: 700;
    margin-bottom: 6px;
  }
  .slot-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin-bottom: 7px;
  }
  .slot-chip {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    min-width: 46px;
    padding: 4px 6px;
    border-radius: 8px;
    border: 1px solid var(--border-strong);
    background: rgba(5, 9, 15, 0.5);
    font-size: 9px;
    color: var(--muted);
    line-height: 1.5;
  }
  .slot-chip strong {
    font-size: 11px;
    color: #e8eef8;
  }
  .slot-chip.input {
    border-color: rgba(255, 211, 138, 0.75);
    background: rgba(255, 180, 84, 0.14);
  }
  .slot-chip.fuel {
    border-color: rgba(255, 130, 70, 0.8);
    background: rgba(255, 110, 50, 0.14);
  }
  .slot-chip.output {
    border-color: rgba(122, 196, 128, 0.8);
    background: rgba(122, 196, 128, 0.14);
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
  .process-list {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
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
    color: #1b1005;
    background: var(--accent);
    border-color: rgba(255, 224, 170, 0.7);
    font-weight: 700;
  }
  .toggle.on .knob {
    background: #1b1005;
  }
  .field-warning {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    color: #ffd38a;
    font-size: 11px;
    line-height: 1.6;
  }
  .process-row {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding: 6px 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.35);
  }
  .rule-num {
    width: 19px;
    height: 19px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    font-size: 10px;
    font-weight: 700;
    color: #1b1005;
    background: var(--accent);
    flex: 0 0 auto;
    margin-top: 2px;
  }
  .process-fields {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) minmax(0, 0.6fr) auto minmax(0, 1.6fr) minmax(0, 0.6fr) minmax(0, 0.8fr);
    gap: 4px;
    align-items: end;
    flex: 1 1 auto;
    min-width: 0;
  }
  .mini-field {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 9px;
    color: var(--muted);
    min-width: 0;
  }
  .mini-field span {
    white-space: nowrap;
  }
  .mini-field .input {
    padding: 3px 5px;
    font-size: 10.5px;
    min-width: 0;
    width: 100%;
  }
  .rule-arrow {
    align-self: center;
    color: var(--accent);
    font-size: 12px;
    padding-top: 10px;
  }
  .small-ico {
    width: 24px;
    height: 24px;
    flex: 0 0 auto;
  }
  .sync-card p {
    margin: 0;
    font-size: 11px;
    line-height: 1.9;
    color: var(--muted);
  }
  .sync-card strong {
    color: #ffe0b5;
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
    .process-fields {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .rule-arrow {
      display: none;
    }
  }
</style>
