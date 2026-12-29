<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '../lib/state.svelte';
  import { t } from '../lib/i18n.svelte';
  import { api } from '../lib/bridge';
  import type { ExportPreview } from '../lib/types';
  import Icon from './Icon.svelte';

  let preview = $state<ExportPreview | null>(null);
  let loadingPreview = $state(false);
  let working = $state<'sources' | 'build' | 'confirm' | null>(null);
  let showLog = $state(false);
  let showBootLog = $state(false);
  let bootWorking = $state(false);
  let selectedLoader = $state<'fabric' | 'neoforge'>('fabric');
  let lastMessage = $state('');
  let lastOk = $state<boolean | null>(null);

  const exp = $derived(app.snapshot?.export ?? null);
  const pending = $derived(exp?.pendingDiff ?? []);
  const buildStatus = $derived(exp?.buildStatus ?? 'idle');
  const target = $derived(app.snapshot?.project.meta.target ?? null);
  const errorsCount = $derived(app.snapshot?.validation.errors.length ?? 0);
  const warningsCount = $derived(app.snapshot?.validation.warnings.length ?? 0);
  const logTail = $derived(exp?.logTail ?? []);
  const boot = $derived(app.snapshot?.boot ?? null);
  const matrix = $derived(app.snapshot?.targetMatrix ?? null);
  const neoAvailable = $derived(Boolean(matrix?.neoforgeGatePassed && matrix?.projectReadyForNeoforge));
  const bootLog = $derived(boot?.logLines ?? []);
  const jarName = $derived(
    exp?.jarPath ? exp.jarPath.split(/[\\/]/).pop() ?? exp.jarPath : ''
  );

  async function refreshPreview() {
    loadingPreview = true;
    try {
      preview = await api.exportPreview();
    } catch {
      preview = null;
    } finally {
      loadingPreview = false;
    }
  }

  onMount(refreshPreview);

  async function runExport(build: boolean, confirm: boolean) {
    working = build ? 'build' : confirm ? 'confirm' : 'sources';
    lastMessage = '';
    lastOk = null;
    try {
      const res = await api.exportProject({ dir: null, build, confirmOverwrite: confirm, loader: selectedLoader });
      app.handleFocus(res.snapshot);
      lastMessage = res.messageFa;
      lastOk = res.ok;
      if (res.ok) {
        app.notify('ok', res.messageFa);
      } else {
        const needsConfirm = res.snapshot.export.pendingDiff.length > 0;
        app.notify(needsConfirm ? 'info' : 'error', res.messageFa);
      }
      await refreshPreview();
    } catch (err) {
      lastOk = false;
      lastMessage = 'یه مشکلی موقع export پیش اومد؛ دوباره امتحان کن.';
      app.notify('error', lastMessage, String(err));
    } finally {
      working = null;
    }
  }


  async function runBoot() {
    if (bootWorking) return;
    bootWorking = true;
    lastMessage = '';
    lastOk = null;
    try {
      const res = await api.bootTest({ dir: null, jar: exp?.jarPath ?? null, timeoutSecs: 180 });
      app.handleFocus(res.snapshot);
      lastMessage = res.messageFa;
      lastOk = res.ok;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      lastMessage = 'تست سرور شروع نشد؛ دوباره امتحان کن.';
      app.notify('error', lastMessage, String(err));
    } finally {
      bootWorking = false;
    }
  }

  function statusTone(status: string): string {
    if (status === 'جدید') return 'ok';
    if (status === 'عوض شد') return 'warn';
    if (status === 'حذف می‌شه') return 'danger';
    return '';
  }

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }
</script>

<div class="panel-body">
  {#if target}
    <div class="target-card">
      <div class="target-head">
        <span class="pill accent"><Icon name="cube" size={12} /> {selectedLoader === 'neoforge' ? 'NeoForge' : 'Fabric'}</span>
        <span class="pill ltr mono">Minecraft {target.minecraft}</span>
      </div>
      <div class="row wrap" data-testid="export-loader-select">
        <button
          class="pill loader-pick"
          class:active-pick={selectedLoader === 'fabric'}
          onclick={() => (selectedLoader = 'fabric')}
          aria-pressed={selectedLoader === 'fabric'}
          data-testid="export-loader-fabric"
        >Fabric</button>
        <button
          class="pill loader-pick"
          class:active-pick={selectedLoader === 'neoforge'}
          onclick={() => (selectedLoader = 'neoforge')}
          disabled={!neoAvailable}
          aria-pressed={selectedLoader === 'neoforge'}
          data-testid="export-loader-neoforge"
          title={neoAvailable ? 'خروجی پاریتی‌شدهٔ NeoForge' : 'برای این پروژه هنوز نوع‌های پشتیبانی‌نشده دارد'}
        >NeoForge</button>
      </div>
      {#if matrix}
        <div class="row wrap" data-testid="export-loader-gate">
          <span class="pill ok">Fabric فعال</span>
          {#if matrix.neoforgeGatePassed && matrix.projectReadyForNeoforge}
            <span class="pill ok" data-testid="export-neoforge-ready">NeoForge فعال — پاریتی تست‌شده</span>
          {:else if matrix.neoforgeGatePassed}
            <span class="pill warn" data-testid="export-neoforge-pending">
              NeoForge برای این پروژه آماده نیست: {matrix.projectUnsupportedKinds.join('، ')}
            </span>
          {:else}
            <span class="pill warn" data-testid="export-neoforge-pending">NeoForge: به‌زودی — منتظر تست پاریتی</span>
          {/if}
        </div>
      {/if}
      <div class="pins ltr mono">
        <span>Loader {target.loader}</span>
        <span>API {target.fabricApi}</span>
        <span>Loom {target.loom}</span>
        <span>Gradle {target.gradle}</span>
        <span>Java {target.java}</span>
      </div>
      <div class="row wrap status-row">
        {#if errorsCount === 0}
          <span class="pill ok"><Icon name="check" size={11} /> آمادهٔ export</span>
        {:else}
          <span class="pill danger"><Icon name="warning" size={11} /> {fa(errorsCount)} ایراد</span>
        {/if}
        {#if warningsCount > 0}
          <span class="pill warn">{fa(warningsCount)} هشدار</span>
        {/if}
      </div>
    </div>

    {#if errorsCount > 0}
      <div class="notice danger">
        <Icon name="warning" size={14} />
        <span>تا وقتی ایرادهای پروژه درست نشده، export انجام نمی‌شه. از نوار بالا تعدادشون رو ببین و درستشون کن.</span>
      </div>
    {/if}

    <div class="diff-card" data-testid="export-preview-card">
      <div class="card-head">
        <span class="card-title"><Icon name="folder" size={13} /> {t('خلاصهٔ تغییرات')}</span>
        <button
          class="icon-btn"
          onclick={refreshPreview}
          aria-label={t('تازه‌سازی خلاصه')}
          title={t('تازه‌سازی')}
          disabled={loadingPreview || working !== null}
          data-testid="export-refresh"
        >
          <Icon name="refresh" size={14} />
        </button>
      </div>
      {#if loadingPreview && !preview}
        <span class="hint">داره فایل‌ها رو نگاه می‌کنه…</span>
      {:else if preview}
        <p class="summary" data-testid="export-summary">{preview.summaryFa}</p>
        {#if preview.files.length > 0}
          <div class="diff-list" role="list" data-testid="export-diff-list">
            {#each preview.files.slice(0, 40) as f (f.path)}
              <div class="diff-row" role="listitem">
                <span class="kind ltr mono">{f.kind}</span>
                <span class="path ltr mono" title={f.path}>{f.path}</span>
                <span class="pill {statusTone(f.statusFa)}">{f.statusFa}</span>
              </div>
            {/each}
            {#if preview.files.length > 40}
              <div class="more faint">و {fa(preview.files.length - 40)} فایل دیگه…</div>
            {/if}
          </div>
        {/if}
      {:else}
        <span class="hint">خلاصهٔ تغییرات خالی بود؛ دوباره تازه‌سازی کن.</span>
      {/if}
    </div>

    {#if pending.length > 0}
      <div class="confirm-card" data-testid="export-confirm-card">
        <div class="row">
          <span class="pill warn"><Icon name="warning" size={11} /> بازنویسی لازمه</span>
          <span class="grow"></span>
          <span class="faint">{fa(pending.length)} تغییر</span>
        </div>
        <p class="hint">
          فایل‌های این پوشه از قبل هستن. اول تغییراتش رو ببین؛ اگه اوکیه، با یه تأیید بازنویسی می‌شن. فایل‌هایی که خودت
          ساخته‌ای پاک نمی‌شن.
        </p>
        <div class="diff-list small" role="list">
          {#each pending.slice(0, 24) as f (f.path)}
            <div class="diff-row" role="listitem">
              <span class="path ltr mono" title={f.path}>{f.path}</span>
              <span class="pill {statusTone(f.statusFa)}">{f.statusFa}</span>
            </div>
          {/each}
        </div>
        <div class="row">
          <button
            class="btn primary small grow"
            onclick={() => runExport(true, true)}
            disabled={working !== null || errorsCount > 0}
            data-testid="export-confirm-build"
          >
            <Icon name="check" size={13} />
            تأیید کن و jar بساز
          </button>
          <button
            class="btn small"
            onclick={() => runExport(false, true)}
            disabled={working !== null || errorsCount > 0}
            data-testid="export-confirm-sources"
          >
            فقط سورس‌ها
          </button>
        </div>
      </div>
    {:else}
      <div class="actions-card">
        <button
          class="btn primary"
          onclick={() => runExport(true, false)}
          disabled={working !== null || errorsCount > 0}
          data-testid="export-build"
        >
          {#if working === 'build'}
            <span class="spin"></span>
            {t('در حال کامپایل…')}
          {:else}
            <Icon name="export" size={15} />
            {t('بساز و jar بگیر')}
          {/if}
        </button>
        <button
          class="btn"
          onclick={() => runExport(false, false)}
          disabled={working !== null || errorsCount > 0}
          data-testid="export-sources"
        >
          {#if working === 'sources'}
            <span class="spin"></span>
            {t('در حال نوشتن…')}
          {:else}
            <Icon name="folder" size={14} />
            {t('فقط سورس‌های جاوا')}
          {/if}
        </button>
        <p class="hint">
          اولین بار برای ساخت jar، Gradle باید کتابخانه‌های Minecraft و {selectedLoader === 'neoforge' ? 'NeoForge' : 'Fabric'} رو از اینترنت بگیره؛ بعدش از حافظهٔ خودش
          سریع‌تر می‌سازه.
          {#if selectedLoader === 'neoforge'}
            خروجی NeoForge فقط برای نوع‌های پاریتی‌شده فعاله و تست سرور داخل برنامه فعلاً Fabric رو اجرا می‌کنه؛ تست واقعی NeoForge در CI انجام می‌شه.
          {/if}
        </p>
      </div>
    {/if}

    {#if exp?.lastExportDir || buildStatus !== 'idle' || jarName}
      <div class="build-card" data-testid="export-build-card">
        <div class="card-head">
          <span class="card-title"><Icon name="cube" size={13} /> {t('آخرین خروجی')}</span>
          {#if buildStatus === 'success'}
            <span class="pill ok"><Icon name="check" size={11} /> آماده</span>
          {:else if buildStatus === 'failed'}
            <span class="pill danger">{t('ناموفق')}</span>
          {:else if buildStatus === 'building'}
            <span class="pill warn"><span class="spin tiny"></span> در حال ساخت</span>
          {:else}
            <span class="pill">سورس</span>
          {/if}
        </div>
        {#if exp?.lastExportDir}
          <div class="path-line">
            <span class="tiny-label">{t('پوشهٔ خروجی')}</span>
            <span class="ltr mono path ellipsis" title={exp.lastExportDir}>{exp.lastExportDir}</span>
          </div>
        {/if}
        {#if jarName}
          <div class="jar-line">
            <span class="jar-badge"><Icon name="cube" size={15} /></span>
            <div class="jar-meta">
              <span class="tiny-label">{t('فایل jar آماده')}</span>
              <span class="ltr mono jar-name ellipsis" title={exp?.jarPath ?? ''} data-testid="export-jar-name">{jarName}</span>
            </div>
          </div>
        {/if}
        {#if exp?.buildMessageFa}
          <p class="build-msg" data-testid="export-build-message">{exp.buildMessageFa}</p>
        {/if}
        {#if logTail.length > 0}
          <button class="expander" onclick={() => (showLog = !showLog)} aria-expanded={showLog}>
            <Icon name="chevron" size={13} />
            {t('لاگ ساخت')}
            <span class="faint">{fa(logTail.length)} خط</span>
          </button>
          {#if showLog}
            <pre class="log ltr mono" data-testid="export-log">{logTail.slice(-40).join('\n')}</pre>
          {/if}
        {/if}
      </div>
    {/if}

    <div class="boot-card" data-testid="boot-card">
      <div class="card-head">
        <span class="card-title"><Icon name="check" size={13} /> {t('تست سرور واقعی')}</span>
        {#if boot?.state === 'passed'}
          <span class="pill ok"><Icon name="check" size={11} /> قبول شد</span>
        {:else if boot?.state === 'failed'}
          <span class="pill danger">{t('ناموفق')}</span>
        {:else if boot?.state === 'running' || bootWorking}
          <span class="pill warn"><span class="spin tiny"></span> در حال اجرا</span>
        {:else}
          <span class="pill">انجام نشده</span>
        {/if}
      </div>
      <p class="hint">
        jar رو می‌بره روی یه سرور Fabric واقعی و بدون صفحه بالا می‌آره تا مطمئن شیم سرور Done می‌ده، شناسه‌ها شناخته می‌شن، دستور ساخت لود می‌شه و تمیز خاموش می‌شه.
      </p>
      <button
        class="btn small"
        onclick={runBoot}
        disabled={bootWorking || working !== null || errorsCount > 0 || !exp?.jarPath}
        data-testid="boot-test"
      >
        {#if bootWorking}
          <span class="spin tiny"></span>
          در حال تست سرور…
        {:else}
          <Icon name="cube" size={13} />
          {t('تست سرور واقعی')}
        {/if}
      </button>
      {#if boot && boot.state !== 'idle'}
        <div class="boot-checks" data-testid="boot-checks">
          <span class="pill" class:ok={boot.doneSeen} class:danger={!boot.doneSeen}>رسیدن به Done</span>
          <span class="pill" class:ok={boot.modLoaded} class:danger={!boot.modLoaded}>لود مود</span>
          <span class="pill" class:ok={boot.registriesOk} class:danger={!boot.registriesOk}>شناسه‌ها</span>
          <span class="pill" class:ok={boot.recipeOk} class:danger={!boot.recipeOk}>دستور ساخت</span>
          <span class="pill" class:ok={boot.cleanShutdown} class:danger={!boot.cleanShutdown}>خاموشی تمیز</span>
        </div>
        {#if boot.messageFa}
          <p class="summary" data-testid="boot-message">{boot.messageFa}</p>
        {/if}
        {#if bootLog.length > 0}
          <button class="expander" onclick={() => (showBootLog = !showBootLog)} aria-expanded={showBootLog}>
            <Icon name="chevron" size={13} />
            لاگ سرور تست
            <span class="faint">{fa(bootLog.length)} خط</span>
          </button>
          {#if showBootLog}
            <pre class="log ltr mono" data-testid="boot-log">{bootLog.slice(-30).join('\n')}</pre>
          {/if}
        {/if}
      {/if}
    </div>

    {#if lastMessage}
      <div class="notice" class:ok={lastOk === true} class:danger={lastOk === false} data-testid="export-message">
        <Icon name={lastOk ? 'check' : 'info'} size={13} />
        <span>{lastMessage}</span>
      </div>
    {/if}

    <div class="credit-note">
      <Icon name="shield" size={13} />
      <span>هیچ فایل Mojang توی خروجی نیست؛ همهٔ بافت‌ها با قلم‌مو یا سازندهٔ خودکار بلاکیا ساخته شدن.</span>
    </div>
  {/if}
</div>

<style>
  .panel-body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 11px;
    height: 100%;
    min-height: 0;
    overflow-y: auto;
  }
  .target-card,
  .diff-card,
  .confirm-card,
  .actions-card,
  .build-card,
  .boot-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 9px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .loader-pick { cursor: pointer; font-family: inherit; }
  .loader-pick.active-pick { border-color: rgba(110,224,170,0.55); color: #9df0d0; background: rgba(110,224,170,0.1); }
  .loader-pick:disabled { opacity: 0.5; cursor: not-allowed; }
  .target-card {
    border-color: rgba(255, 180, 84, 0.24);
    background: linear-gradient(180deg, rgba(255, 180, 84, 0.07), rgba(255, 255, 255, 0.012));
  }
  .target-head {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-wrap: wrap;
  }
  .pins {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 8px;
    font-size: 9px;
    color: var(--faint);
  }
  .status-row {
    gap: 4px;
  }
  .card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }
  .card-title {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text-soft);
  }
  .summary {
    margin: 0;
    font-size: 11px;
    color: var(--text-soft);
    line-height: 1.6;
  }
  .diff-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 168px;
    overflow-y: auto;
    padding: 4px;
    border-radius: 8px;
    background: rgba(5, 9, 15, 0.45);
    border: 1px solid var(--border);
  }
  .diff-list.small {
    max-height: 120px;
  }
  .diff-row {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    padding: 2px 3px;
    border-radius: 5px;
  }
  .diff-row:hover {
    background: rgba(255, 255, 255, 0.04);
  }
  .kind {
    width: 42px;
    flex: 0 0 auto;
    font-size: 8px;
    color: var(--faint);
    text-transform: uppercase;
  }
  .boot-checks {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .boot-checks .pill.ok {
    border-color: rgba(102, 224, 176, 0.35);
  }
  .boot-checks .pill.danger {
    border-color: rgba(255, 107, 107, 0.35);
  }
  .path {
    flex: 1 1 auto;
    min-width: 0;
    font-size: 9px;
    line-height: 1.35;
    color: var(--text-soft);
    white-space: normal;
    overflow-wrap: anywhere;
    word-break: break-all;
  }
  .diff-row .pill {
    font-size: 8.5px;
    padding: 0 6px;
  }
  .more {
    font-size: 9px;
    text-align: center;
    padding: 3px;
  }
  .actions-card .btn {
    width: 100%;
  }
  .confirm-card {
    border-color: rgba(255, 209, 102, 0.35);
    background: linear-gradient(180deg, rgba(255, 209, 102, 0.08), rgba(255, 209, 102, 0.02));
  }
  .notice {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding: 7px 8px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
    color: var(--text-soft);
    font-size: 10.5px;
    line-height: 1.6;
  }
  .notice :global(svg) {
    margin-top: 2px;
    color: var(--info);
    flex: 0 0 auto;
  }
  .notice.ok {
    border-color: rgba(102, 224, 176, 0.3);
    background: var(--ok-soft);
  }
  .notice.ok :global(svg) {
    color: var(--ok);
  }
  .notice.danger {
    border-color: rgba(255, 133, 133, 0.3);
    background: var(--danger-soft);
  }
  .notice.danger :global(svg) {
    color: var(--danger);
  }
  .path-line,
  .jar-line {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
  }
  .path-line {
    flex-direction: column;
    align-items: stretch;
    gap: 1px;
  }
  .tiny-label {
    font-size: 9px;
    color: var(--faint);
  }
  .jar-badge {
    width: 34px;
    height: 34px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    background: var(--ok-soft);
    border: 1px solid rgba(102, 224, 176, 0.3);
    color: var(--ok);
    flex: 0 0 auto;
  }
  .jar-meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .jar-name {
    font-size: 10px;
    color: var(--ok);
  }
  .build-msg {
    margin: 0;
    font-size: 10.5px;
    color: var(--text-soft);
    line-height: 1.55;
  }
  .expander {
    display: flex;
    align-items: center;
    gap: 5px;
    width: 100%;
    padding: 5px 7px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    color: var(--text-soft);
    font-size: 10px;
    text-align: right;
  }
  .expander .faint {
    margin-inline-start: auto;
    font-size: 9px;
  }
  .log {
    margin: 0;
    max-height: 150px;
    overflow: auto;
    padding: 7px;
    border-radius: 8px;
    background: #070b11;
    border: 1px solid var(--border);
    color: #b8c7da;
    font-size: 9px;
    line-height: 1.5;
    white-space: pre-wrap;
    user-select: text;
  }
  .credit-note {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    font-size: 9.5px;
    color: var(--faint);
    line-height: 1.55;
    padding: 2px 2px 6px;
  }
  .credit-note :global(svg) {
    color: var(--ok);
    margin-top: 2px;
  }
  .hint {
    margin: 0;
    font-size: 10px;
    color: var(--faint);
    line-height: 1.6;
  }
  .spin {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    border: 2px solid rgba(42, 23, 4, 0.25);
    border-top-color: var(--accent-ink);
    animation: spin 0.8s linear infinite;
    display: inline-block;
    flex: 0 0 auto;
  }
  .spin.tiny {
    width: 9px;
    height: 9px;
    border-color: rgba(255, 209, 102, 0.25);
    border-top-color: var(--warn);
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
