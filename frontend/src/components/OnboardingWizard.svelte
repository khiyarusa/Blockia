<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { t } from '../lib/i18n.svelte';
  import Icon from './Icon.svelte';

  interface Props {
    onDone: () => void;
  }
  let { onDone }: Props = $props();

  let modId = $state('my_mod');
  let nameFa = $state('مود تازه');
  let nameEn = $state('My New Mod');
  let itemFa = $state('آیتم اول');
  let itemEn = $state('First Item');
  let itemId = $state('');
  let error = $state<string | null>(null);
  let working = $state(false);

  function syncItemId() {
    const mod = modId.trim() || 'my_mod';
    if (!itemId.trim() || itemId.startsWith('__auto__')) {
      itemId = `${mod}:first_item`;
      itemId = `__auto__${itemId}`;
      itemId = itemId.replace('__auto__', '');
    }
  }

  async function finish() {
    error = null;
    const mod = modId.trim();
    if (!/^[a-z][a-z0-9_]*$/.test(mod)) {
      error = 'شناسهٔ مود باید با حرف کوچک انگلیسی شروع بشه و فقط حرف کوچک، عدد و _ داشته باشه (مثل firecraft).';
      return;
    }
    const finalItemId = itemId.trim() || `${mod}:first_item`;
    working = true;
    try {
      const out = await app.runTransaction(
        [
          { cmd: 'SetProjectMeta', update: { field: 'modId', value: mod } },
          { cmd: 'SetProjectMeta', update: { field: 'nameFa', value: nameFa.trim() || 'مود تازه' } },
          { cmd: 'SetProjectMeta', update: { field: 'nameEn', value: nameEn.trim() || 'My New Mod' } },
          {
            cmd: 'CreateItem',
            id: finalItemId,
            nameFa: itemFa.trim() || 'آیتم اول',
            nameEn: itemEn.trim() || 'First Item',
            maxStack: 64
          }
        ],
        'user',
        { labelFa: 'شروع پروژه با ویزارد اولیه', labelEn: 'First-run wizard setup' }
      );
      if (!out) {
        error = app.errorField?.message ?? 'ساختن پروژه انجام نشد؛ ورودی‌ها رو چک کن.';
        return;
      }
      localStorage.setItem('blockia.onboarded', '1');
      onDone();
      app.open('tutorial');
      app.notify('ok', 'پروژه ساخته شد و آیتم اول اضافه شد؛ ادامهٔ آموزش رو ببین.');
    } finally {
      working = false;
    }
  }
</script>

<div class="obverse" role="dialog" aria-modal="true" aria-label={t('ویزارد شروع سریع')} data-testid="onboarding-wizard">
  <div class="wizard">
    <header class="wiz-head">
      <span class="ico"><Icon name="sparkle" size={20} /></span>
      <div class="grow">
        <h2>{t('خوش اومدی! بذار اولین مودت رو شروع کنیم.')}</h2>
        <p class="hint">
          سه چیز کوچیک رو مشخص کن: اسم مود، شناسهٔ انگلیسی و اولین آیتم. همه‌چیز با یه تراکنش قابل برگشت ساخته می‌شه و بعدش
          آموزش گام‌به‌گام باز می‌شه.
        </p>
      </div>
    </header>
    <div class="grid2">
      <label>شناسهٔ مود (انگلیسی کوچیک)
        <input class="ltr mono" bind:value={modId} oninput={syncItemId} placeholder="firecraft" data-testid="wizard-mod-id" />
      </label>
      <label>اسم فارسی مود
        <input bind:value={nameFa} placeholder="مود تازه" data-testid="wizard-name-fa" />
      </label>
      <label>اسم انگلیسی مود
        <input class="ltr" bind:value={nameEn} placeholder="My New Mod" data-testid="wizard-name-en" />
      </label>
      <label>اسم فارسی اولین آیتم
        <input bind:value={itemFa} placeholder="آیتم اول" data-testid="wizard-item-fa" />
      </label>
      <label>اسم انگلیسی اولین آیتم
        <input class="ltr" bind:value={itemEn} placeholder="First Item" data-testid="wizard-item-en" />
      </label>
      <label>شناسهٔ اولین آیتم
        <input class="ltr mono" bind:value={itemId} placeholder={`${modId}:first_item`} data-testid="wizard-item-id" />
      </label>
    </div>
    {#if error}
      <div class="field-error" data-testid="wizard-error"><Icon name="warning" size={12} /> {error}</div>
    {/if}
    <div class="row wrap">
      <button class="btn primary" onclick={finish} disabled={working} data-testid="wizard-finish">
        {#if working}<span class="spin tiny"></span>{:else}<Icon name="check" size={14} />{/if}
        بساز و برو به آموزش
      </button>
      <span class="hint">بعداً با Ctrl+Z می‌تونی کل این کار رو برگردونی.</span>
    </div>
  </div>
</div>

<style>
  .obverse { position: fixed; inset: 0; z-index: 150; display: grid; place-items: center; background: rgba(5, 8, 13, 0.66); backdrop-filter: blur(5px); padding: 18px; }
  .wizard { width: min(680px, 100%); max-height: 90vh; overflow-y: auto; display: flex; flex-direction: column; gap: 12px; padding: 16px; border-radius: 18px; border: 1px solid var(--border-strong); background: var(--panel-solid); box-shadow: var(--shadow-panel); direction: inherit; text-align: start; }
  .wiz-head { display: flex; align-items: flex-start; gap: 10px; }
  .ico { display: grid; place-items: center; width: 40px; height: 40px; border-radius: 12px; background: var(--accent-soft); color: var(--accent); flex: 0 0 auto; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h2 { margin: 0 0 4px; font-size: 16px; }
  .hint { margin: 0; font-size: 11px; line-height: 1.75; color: var(--muted); }
  .grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  label { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--muted); }
  input { padding: 7px 9px; border-radius: 9px; border: 1px solid var(--border); background: rgba(0,0,0,0.28); color: var(--text); font-size: 12px; }
  .row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .field-error { display: flex; align-items: center; gap: 5px; padding: 6px 8px; border-radius: 8px; border: 1px solid rgba(255,110,110,0.4); background: rgba(255,110,110,0.08); color: #ffb0b0; font-size: 10.5px; }
  @media (max-width: 700px) { .grid2 { grid-template-columns: 1fr; } }
</style>
