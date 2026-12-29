<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type { Node } from '../lib/types';
  import Icon from './Icon.svelte';

  let working = $state<string | null>(null);
  let message = $state('');
  let lastOk = $state<boolean | null>(null);
  let elapsedMs = $state<number | null>(null);

  const snap = $derived(app.snapshot);
  const nodes = $derived((snap ? Object.values(snap.project.nodes) : []) as Node[]);
  const items = $derived(nodes.filter((n): n is Extract<Node, { kind: 'item' }> => n.kind === 'item'));
  const blocks = $derived(nodes.filter((n): n is Extract<Node, { kind: 'block' }> => n.kind === 'block'));
  const recipes = $derived(nodes.filter((n): n is Extract<Node, { kind: 'recipe' }> => n.kind === 'recipe'));
  const texturedItems = $derived(items.filter((i) => Boolean(i.textureRef)));
  const firstItem = $derived(items[0] ?? null);
  const firstBlock = $derived(blocks[0] ?? null);
  const exportDir = $derived(snap?.export?.lastExportDir ?? '');
  const jarPath = $derived(snap?.export?.jarPath ?? '');
  const bootPassed = $derived(snap?.boot?.state === 'passed');
  const steps = $derived([
    {
      id: 'item',
      done: items.length > 0,
      title: 'اولین آیتم رو بساز',
      hint: 'با ویزارد اولیه یا دکمهٔ «آیتم جدید» توی صفحهٔ آیتم‌ها یه آیتم بساز.'
    },
    {
      id: 'texture',
      done: texturedItems.length > 0,
      title: 'به آیتمت بافت بده',
      hint: 'یه بافت ۱۶×۱۶ ساده بساز و به آیتم وصلش کن تا توی بازی درست دیده بشه.'
    },
    {
      id: 'block',
      done: blocks.length > 0,
      title: 'یه بلوک بساز',
      hint: 'بلوک با یه کلیک ساخته می‌شه و کنار آیتم‌ها توی خروجی میاد.'
    },
    {
      id: 'recipe',
      done: recipes.length > 0,
      title: 'یه دستور ساخت بساز',
      hint: 'دستور ساخت نشون می‌ده بازیکن چطور آیتم یا بلوک رو درست کنه.'
    },
    {
      id: 'jar',
      done: Boolean(jarPath) && bootPassed,
      title: 'خروجی jar و تست سرور واقعی',
      hint: 'آخرین قدم: Gradle jar رو می‌سازه و روی سرور واقعی Fabric بالا می‌آد تا مطمئن بشیم سالم لود می‌شه.'
    }
  ]);
  const doneCount = $derived(steps.filter((s) => s.done).length);

  async function addTexture() {
    if (!firstItem || working) return;
    working = 'texture';
    message = '';
    try {
      const modId = snap?.project.meta.modId ?? 'mod';
      const texId = `${modId}:tutorial_texture`;
      let texUuid = nodes.find((n) => n.kind === 'texture' && n.id === texId)?.uuid ?? '';
      if (!texUuid) {
        const res = await app.runCommand({
          cmd: 'CreateTexture',
          id: texId,
          size: 16,
          fillRgba: [255, 156, 74, 255],
          provenance: {
            source: 'blockia-tutorial',
            author: 'تیم بلاکیا',
            license: 'CC0-1.0',
            url: null,
            date: '2026-12-29',
            note: 'بافت سادهٔ آموزشی بلاکیا'
          }
        });
        if (!res || !res.createdNodes[0]) {
          lastOk = false;
          message = app.errorField?.message ?? 'ساختن بافت آموزشی نشد.';
          return;
        }
        texUuid = res.createdNodes[0];
      }
      const linked = await app.runCommand({
        cmd: 'SetItemField',
        uuid: firstItem.uuid,
        update: { field: 'textureRef', value: texUuid }
      });
      lastOk = Boolean(linked);
      message = linked ? 'بافت ۱۶×۱۶ ساخته و به آیتم وصل شد.' : app.errorField?.message ?? 'اتصال بافت انجام نشد.';
      if (linked) app.notify('ok', message);
    } finally {
      working = null;
    }
  }

  async function addBlock() {
    if (working) return;
    working = 'block';
    message = '';
    try {
      const modId = snap?.project.meta.modId ?? 'mod';
      const textureRef =
        nodes.find((n) => n.kind === 'texture')?.uuid ??
        null;
      const res = await app.runCommand({
        cmd: 'CreateBlock',
        id: `${modId}:tutorial_block`,
        nameFa: 'بلوک آموزشی',
        nameEn: 'Tutorial Block',
        hardness: 3,
        textureRef
      });
      lastOk = Boolean(res);
      message = res ? 'بلوک آموزشی با موفقیت ساخته شد.' : app.errorField?.message ?? 'ساختن بلوک نشد.';
      if (res) app.notify('ok', message);
    } finally {
      working = null;
    }
  }

  async function addRecipe() {
    if (!firstItem || !firstBlock || working) return;
    working = 'recipe';
    message = '';
    try {
      const modId = snap?.project.meta.modId ?? 'mod';
      const made = await app.runCommand({
        cmd: 'CreateRecipe',
        id: `${modId}:tutorial_block_recipe`,
        result: firstBlock.uuid,
        resultCount: 1,
        recipeType: 'shaped'
      });
      if (!made || !made.createdNodes[0]) {
        lastOk = false;
        message = app.errorField?.message ?? 'ساختن دستور ساخت نشد.';
        return;
      }
      const recipeUuid = made.createdNodes[0];
      const cells = [
        [0, 0],
        [1, 0],
        [0, 1],
        [1, 1]
      ];
      const out = await app.runTransaction(
        cells.map(([x, y]) => ({
          cmd: 'SetRecipeCell' as const,
          uuid: recipeUuid,
          x,
          y,
          value: firstItem.uuid
        })),
        'user',
        { labelFa: 'چیدن دستور ساخت آموزشی', labelEn: 'Tutorial recipe cells' }
      );
      lastOk = Boolean(out);
      message = out ? 'دستور ساخت ۲×۲ ساخته شد.' : app.errorField?.message ?? 'چیدن خانه‌های دستور ساخت نشد.';
      if (out) app.notify('ok', message);
    } finally {
      working = null;
    }
  }

  async function buildAndBoot() {
    if (working) return;
    working = 'build';
    message = '';
    const started = performance.now();
    try {
      const exp = await api.exportProject({ dir: null, build: true, confirmOverwrite: true, loader: 'fabric' });
      app.handleFocus(exp.snapshot);
      if (!exp.ok) {
        lastOk = false;
        message = exp.messageFa;
        app.notify('error', message);
        return;
      }
      const res = await api.bootTest({ dir: null, jar: exp.snapshot.export.jarPath, timeoutSecs: 240 });
      app.handleFocus(res.snapshot);
      elapsedMs = Math.round(performance.now() - started);
      lastOk = res.ok;
      message = res.ok
        ? `jar ساخته شد و روی سرور واقعی Fabric قبول شد (${(elapsedMs / 1000).toLocaleString('fa-IR', { maximumFractionDigits: 1 })} ثانیه).`
        : res.messageFa;
      app.notify(res.ok ? 'ok' : 'error', message);
    } catch (err) {
      lastOk = false;
      message = 'ساخت jar یا تست سرور انجام نشد.';
      app.notify('error', message, String(err));
    } finally {
      working = null;
    }
  }
</script>

<div class="panel-body" data-testid="tutorial-panel">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="sparkle" size={18} /></span>
      <div class="grow">
        <h3>آموزش گام‌به‌گام ساخت اولین مود</h3>
        <p class="hint">
          از ساختن آیتم تا گرفتن jar واقعی و تست روی سرور Fabric. هر مرحله با وضعیت واقعی پروژهت تیک می‌خوره؛ هیچ مرحله‌ای
          الکی سبز نمی‌شه.
        </p>
      </div>
      <span class="pill ok" data-testid="tutorial-progress">{doneCount.toLocaleString('fa-IR')} از {steps.length.toLocaleString('fa-IR')}</span>
    </div>
    <div class="bar-track"><div class="bar" style={`width:${Math.round((doneCount / steps.length) * 100)}%`}></div></div>
  </section>

  <section class="card">
    <div class="steps">
      {#each steps as step, i (step.id)}
        <div class="step" class:done={step.done} data-testid={`tutorial-step-${step.id}`}>
          <span class="dot">{#if step.done}<Icon name="check" size={12} />{:else}{i + 1}{/if}</span>
          <div class="grow">
            <strong>{step.title}</strong>
            <p class="hint">{step.hint}</p>
          </div>
          {#if step.id === 'texture' && !step.done}
            <button class="btn small" onclick={addTexture} disabled={working !== null || !firstItem} data-testid="tutorial-add-texture">
              {#if working === 'texture'}<span class="spin tiny"></span>{:else}<Icon name="texture" size={12} />{/if}
              بافت ساده بساز
            </button>
          {:else if step.id === 'block' && !step.done}
            <button class="btn small" onclick={addBlock} disabled={working !== null} data-testid="tutorial-add-block">
              <Icon name="plus" size={12} /> بلوک بساز
            </button>
          {:else if step.id === 'recipe' && !step.done}
            <button class="btn small" onclick={addRecipe} disabled={working !== null || !firstItem || !firstBlock} data-testid="tutorial-add-recipe">
              <Icon name="plus" size={12} /> دستور ساخت بساز
            </button>
          {:else if step.id === 'item' && !step.done}
            <button class="btn small" onclick={() => app.open('item')}>برو به آیتم‌ها</button>
          {:else if step.id === 'jar'}
            {#if jarPath}
              <span class="pill ltr mono" data-testid="tutorial-jar-path">{jarPath}</span>
            {/if}
          {/if}
        </div>
      {/each}
    </div>
    <div class="row wrap">
      <button class="btn primary" onclick={buildAndBoot} disabled={working !== null} data-testid="tutorial-build">
        {#if working === 'build'}<span class="spin tiny"></span>{:else}<Icon name="export" size={14} />{/if}
        ساخت jar و تست سرور واقعی
      </button>
      {#if bootPassed}
        <span class="pill ok" data-testid="tutorial-boot-state">سرور واقعی قبول شد</span>
      {/if}
      {#if elapsedMs !== null}
        <span class="pill ltr mono" data-testid="tutorial-elapsed">{elapsedMs} ms</span>
      {/if}
    </div>
    {#if message}
      <p class="result" class:err={lastOk === false} data-testid="tutorial-message">{message}</p>
    {/if}
  </section>

  <section class="card">
    <div class="section-title">راهنماهای مرتبط</div>
    <div class="row wrap">
      <button class="btn small" onclick={() => app.open('shortcuts')} data-testid="tutorial-shortcuts">
        <Icon name="keyboard" size={12} /> میانبرهای صفحه‌کلید
      </button>
      <button class="btn small" onclick={() => app.open('help')} data-testid="tutorial-help">
        <Icon name="info" size={12} /> راهنمای آفلاین
      </button>
      <button class="btn small" onclick={() => app.open('export')}>
        <Icon name="export" size={12} /> خروجی مود
      </button>
    </div>
  </section>
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 9px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: start; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: var(--accent-soft); color: var(--accent); flex: 0 0 auto; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 10.8px; line-height: 1.7; color: var(--muted); }
  .bar-track { height: 7px; border-radius: 999px; background: rgba(0,0,0,0.3); overflow: hidden; }
  .bar { height: 100%; border-radius: 999px; background: linear-gradient(90deg, var(--ok), var(--accent)); transition: width var(--t-med) var(--ease); }
  .steps { display: flex; flex-direction: column; gap: 6px; }
  .step { display: flex; align-items: center; gap: 8px; padding: 7px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.07); background: rgba(0,0,0,0.16); }
  .step.done { border-color: rgba(95,220,140,0.32); background: rgba(95,220,140,0.05); }
  .dot { display: grid; place-items: center; width: 22px; height: 22px; border-radius: 50%; border: 1px solid var(--border); color: var(--muted); font-size: 10px; flex: 0 0 auto; }
  .step.done .dot { color: #0e1b14; background: var(--ok); border-color: var(--ok); }
  .step strong { font-size: 11px; }
  .row { display: flex; align-items: center; gap: 7px; flex-wrap: wrap; }
  .small { font-size: 10.5px; }
  .result { margin: 0; font-size: 10.8px; line-height: 1.7; color: #8ff0b4; }
  .result.err { color: #ffb0a0; }
  .section-title { font-size: 12px; font-weight: 700; }
</style>
