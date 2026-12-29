<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { t } from '../lib/i18n.svelte';
  import Icon from './Icon.svelte';

  const general = [
    ['Ctrl + K', 'جست‌وجوی دستور (پالت)'],
    ['↑ / ↓', 'حرکت بین گزینه‌ها'],
    ['Enter', 'اجرای گزینهٔ انتخاب‌شده'],
    ['Esc', 'بستن پالت یا پنجره'],
    ['Ctrl + S', 'ذخیرهٔ دستی پروژه'],
    ['Ctrl + Z', 'برگرداندن کار قبلی'],
    ['Ctrl + Y', 'انجام دوباره'],
    ['Ctrl + E', 'رفتن مستقیم به خروجی'],
    ['Ctrl + F', 'جست‌وجوی سریع در شیءها'],
    ['Tab / Shift+Tab', 'حرکت بین کنترل‌ها با حلقهٔ فوکوس واضح']
  ];
  const flow = [
    'Ctrl + K → «ساخت آیتم» → Enter',
    'Tab تا دکمهٔ «آیتم جدید» → Enter',
    'اسم فارسی و انگلیسی رو تایپ کن و Tab بزن',
    'Tab تا «بسازش» → Enter',
    'Ctrl + Z برای برگرداندن ساخت',
    'Ctrl + E برای رفتن به خروجی مود'
  ];
</script>

<div class="panel-body" data-testid="shortcuts-panel">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="keyboard" size={18} /></span>
      <div class="grow">
        <h3>{t('میانبرهای صفحه‌کلید')}</h3>
        <p class="hint">{t('میانبرها با کیبورد کامل کار می‌کنن؛ هیچ کلیکی لازم نیست.')}</p>
      </div>
      <button class="btn small" onclick={() => app.open('objects')} data-testid="shortcuts-close">
        <Icon name="close" size={12} /> {t('بستن میانبرها')}
      </button>
    </div>
    <div class="shortcut-list">
      {#each general as [keys, label] (label)}
        <div class="shortcut-row">
          <span>{t(label)}</span>
          <kbd class="ltr mono">{keys}</kbd>
        </div>
      {/each}
    </div>
  </section>
  <section class="card" data-testid="shortcuts-flow">
    <div class="section-title">{t('مسیر کیبوردی کامل برای ساخت یه آیتم تا خروجی مود:')}</div>
    <ol class="steps">
      {#each flow as step (step)}
        <li>{t(step)}</li>
      {/each}
    </ol>
    <p class="hint">
      موقع حرکت با Tab، دور کنترل فعال یه حلقهٔ نارنجی واضح می‌افته. اگه پالت باز باشه، با فلش‌ها انتخاب کن و با Enter برو؛
      Esc همه‌چیز رو می‌بنده.
    </p>
  </section>
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: start; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(255,190,120,0.14); color: #ffcf8a; flex: 0 0 auto; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 10.8px; line-height: 1.7; color: var(--muted); }
  .shortcut-list { display: flex; flex-direction: column; gap: 4px; }
  .shortcut-row { display: flex; justify-content: space-between; align-items: center; gap: 8px; padding: 5px 7px; border-radius: 8px; background: rgba(0,0,0,0.16); border: 1px solid rgba(255,255,255,0.06); font-size: 10.8px; }
  kbd { padding: 2px 6px; border-radius: 6px; border: 1px solid var(--border-strong); background: rgba(0,0,0,0.35); color: var(--accent-2); font-size: 9.5px; }
  .steps { margin: 0; padding-inline-start: 18px; display: flex; flex-direction: column; gap: 4px; font-size: 11px; line-height: 1.75; color: var(--muted); }
  .section-title { font-size: 12px; font-weight: 700; }
  .small { font-size: 10.5px; }
</style>
