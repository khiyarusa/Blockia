<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { t } from '../lib/i18n.svelte';
  import Icon from './Icon.svelte';
  import logoUrl from '../assets/brand/logo.svg';

  const shortcuts = [
    { keys: 'Ctrl + Z', label: 'برگرداندن آخرین کار' },
    { keys: 'Ctrl + Y', label: 'انجام دوباره' },
    { keys: 'Ctrl + S', label: 'ذخیرهٔ پروژه' },
    { keys: 'Ctrl + E', label: 'رفتن به خروجی مود' },
    { keys: 'Esc', label: 'بستن پنل' }
  ];
</script>

<div class="panel-body">
  <section class="group">
    <h3><Icon name="moon" size={14} /> {t('ظاهر و سرعت')}</h3>
    <div class="setting-row">
      <div class="grow">
        <div class="title">{t('حالت سبک برای سیستم‌های ضعیف')}</div>
        <div class="desc">حرکت‌ها و سایه‌های اضافه خاموش می‌شن تا برنامه روون‌تر باشه.</div>
      </div>
      <button
        class="switch"
        role="switch"
        aria-checked={app.weakMode}
        aria-label="حالت سبک"
        onclick={() => app.toggleWeakMode()}
      ></button>
    </div>
    <div class="setting-row">
      <div class="grow">
        <div class="title">رنگ پروژه</div>
        <div class="desc">رنگ اصلی برنامه با پروژهٔ فعلی هماهنگه.</div>
      </div>
      <span class="accent-dot" style:background={app.snapshot?.project.meta.accent ?? '#ffb454'}></span>
    </div>
  </section>

  <div class="divider"></div>

  <section class="group">
    <h3><Icon name="keyboard" size={14} /> {t('میانبرها')}</h3>
    <div class="keys">
      {#each shortcuts as s}
        <div class="key-row">
          <span>{s.label}</span>
          <kbd class="ltr mono">{s.keys}</kbd>
        </div>
      {/each}
    </div>
  </section>

  <div class="divider"></div>

  <section class="group">
    <h3><Icon name="shield" size={14} /> {t('خروجی و قانون‌ها')}</h3>
    <div class="kv">
      <span>{t('هدف خروجی')}</span>
      <span class="ltr mono">Fabric 26.4.1</span>
    </div>
    <div class="kv">
      <span>{t('نسخهٔ فایل پروژه')}</span>
      <span class="ltr mono">IR v{app.snapshot?.project.irVersion ?? 1}</span>
    </div>
    <p class="desc">
      بلاکیا هیچ فایل یا بافت مال ماینکرفت رو داخل خودش یا مودهای خروجی نمی‌ذاره. هر بافت باید سازنده و مجوز خودش رو داشته باشه.
    </p>
    <p class="desc">فونت وزیرمتن با مجوز OFL 1.1 و آیکن‌ها و لوگوی بلاکیا ساختهٔ همین پروژه‌ان (CC0).</p>
  </section>

  <div class="about">
    <img src={logoUrl} alt="" width="22" height="22" />
    <div>
      <div class="title">بلاکیا</div>
      <div class="creator-line">{t('ساختهٔ امین')}</div>
    </div>
  </div>
</div>

<style>
  .panel-body {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 12px;
    min-height: 0;
    height: 100%;
    overflow-y: auto;
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 9px;
  }
  h3 {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-soft);
  }
  .setting-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .title {
    font-size: 12px;
    color: var(--text);
  }
  .desc {
    margin: 0;
    font-size: 10.8px;
    color: var(--muted);
    line-height: 1.65;
  }
  .accent-dot {
    width: 22px;
    height: 22px;
    border-radius: 8px;
    border: 2px solid rgba(255, 255, 255, 0.25);
    box-shadow: 0 0 14px var(--accent-glow);
  }
  .keys {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .key-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: 11.5px;
    color: var(--text-soft);
    padding: 5px 8px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.025);
    border: 1px solid var(--border);
  }
  kbd {
    padding: 1px 6px;
    border-radius: 5px;
    background: rgba(0, 0, 0, 0.35);
    border: 1px solid var(--border);
    color: var(--accent-2);
    font-size: 10px;
    white-space: nowrap;
  }
  .kv {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 11.5px;
    color: var(--muted);
  }
  .kv .mono {
    color: var(--text-soft);
  }
  .about {
    margin-top: auto;
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 9px;
    border-radius: 11px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .creator-line {
    font-size: 10.5px;
    color: var(--muted);
  }
</style>
