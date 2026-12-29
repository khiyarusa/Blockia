<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type { PublishPlatform } from '../lib/types';
  import Icon from './Icon.svelte';

  let tokenDraft = $state('');
  let platformDraft = $state<PublishPlatform>('modrinth');
  let confirmUpload = $state(false);
  let working = $state<string | null>(null);
  let message = $state('');
  let lastOk = $state<boolean | null>(null);

  const view = $derived(app.snapshot?.publish ?? null);
  const previewOk = $derived(Boolean(view?.payloadValid));
  const selectedTokenPresent = $derived(
    platformDraft === 'modrinth' ? view?.modrinthTokenPresent : view?.curseforgeTokenPresent
  );
  const selectedPayload = $derived(
    platformDraft === 'modrinth' ? view?.modrinthPayloadJson : view?.curseforgePayloadJson
  );

  async function saveToken() {
    if (working) return;
    working = 'token';
    message = '';
    try {
      const res = await api.publishToken({ platform: platformDraft, token: tokenDraft });
      app.handleFocus(res.snapshot);
      lastOk = res.ok;
      message = res.messageFa;
      if (res.ok) tokenDraft = '';
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      message = 'ذخیرهٔ توکن انجام نشد؛ دوباره امتحان کن.';
      app.notify('error', message, String(err));
    } finally {
      working = null;
    }
  }

  async function clearToken() {
    if (working) return;
    working = 'clear';
    message = '';
    try {
      const res = await api.publishToken({ platform: platformDraft, token: '' });
      app.handleFocus(res.snapshot);
      lastOk = res.ok;
      message = res.messageFa;
    } finally {
      working = null;
    }
  }

  async function dryRun(platform: PublishPlatform) {
    if (working) return;
    working = `dry-${platform}`;
    message = '';
    try {
      const res = await api.publishDryRun({ platform });
      app.handleFocus(res.snapshot);
      lastOk = res.ok;
      message = res.messageFa;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      message = 'پیش‌نمایش انتشار انجام نشد.';
      app.notify('error', message, String(err));
    } finally {
      working = null;
    }
  }

  async function upload() {
    if (working) return;
    working = 'upload';
    message = '';
    try {
      const res = await api.publishUpload({ platform: platformDraft, confirm: confirmUpload });
      app.handleFocus(res.snapshot);
      lastOk = res.ok;
      message = res.messageFa;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      message = 'آپلود انجام نشد.';
      app.notify('error', message, String(err));
    } finally {
      working = null;
    }
  }

  async function captureFromPreview() {
    if (working) return;
    const preview = (window as unknown as { __blockiaPreview?: { captureScreenshot?: () => string | null } }).__blockiaPreview;
    const dataUrl = preview?.captureScreenshot?.();
    if (!dataUrl) {
      lastOk = false;
      message = 'پیش‌نمایش سه‌بعدی الان فعال نیست؛ حالت سبک یا رد شدن پیش‌نمایش رو خاموش کن و دوباره امتحان کن.';
      app.notify('error', message);
      return;
    }
    working = 'shot';
    message = '';
    try {
      const res = await api.publishScreenshot({ dataBase64: dataUrl });
      app.handleFocus(res.snapshot);
      lastOk = res.ok;
      message = res.messageFa;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      message = 'ذخیرهٔ اسکرین‌شات نشد.';
      app.notify('error', message, String(err));
    } finally {
      working = null;
    }
  }

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }
</script>

<div class="panel-body" data-testid="publish-section">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="upload" size={18} /></span>
      <div class="grow">
        <h3>انتشار در Modrinth و CurseForge</h3>
        <p class="hint">
          اینجا اول متادیتا و payload آزمایشی ساخته و چک می‌شه. توکن‌ها فقط توی کیف کلید سیستم نگه داشته می‌شن و هیچ‌وقت توی
          لاگ، فایل پروژه یا صفحه دیده نمی‌شن. آپلود فقط با تیک تأیید صریح انجام می‌شه.
        </p>
      </div>
    </div>
    {#if view}
      <div class="pills" data-testid="publish-pills">
        <span class="pill ltr mono">{view.metadata.modId} {view.metadata.version}</span>
        <span class="pill ltr mono">MC {view.metadata.gameVersions.join(', ')}</span>
        <span class="pill ltr mono">{view.metadata.loaders.join(', ')}</span>
        <span class="pill" class:ok={previewOk} class:danger={!previewOk}>
          {previewOk ? 'payload معتبر' : 'payload ناقص'}
        </span>
        <span class="pill" class:ok={view.keyringOk}>{view.keyringOk ? 'کیف کلید آماده' : 'کیف کلید در دسترس نیست'}</span>
      </div>
    {/if}
  </section>

  {#if view}
    <section class="card" data-testid="publish-metadata">
      <div class="section-title">متادیتای پروژه</div>
      <div class="meta-grid">
        <div><span>اسم</span><strong>{view.metadata.name}</strong></div>
        <div><span>شناسه</span><strong class="ltr mono">{view.metadata.modId}</strong></div>
        <div><span>نسخه</span><strong class="ltr mono">{view.metadata.version}</strong></div>
        <div><span>مجوز</span><strong>{view.metadata.license || '—'}</strong></div>
        <div><span>سازنده</span><strong>{view.metadata.authors.join('، ') || '—'}</strong></div>
        <div><span>لودرها</span><strong class="ltr mono">{view.metadata.loaders.join('، ')}</strong></div>
      </div>
      <p class="hint">{view.metadata.summary || 'توضیح کوتاه خالیه.'}</p>
      {#if view.validationErrors.length > 0}
        <div class="issues" data-testid="publish-issues">
          {#each view.validationErrors as err (err)}
            <div class="issue-line"><Icon name="warning" size={11} /> {err}</div>
          {/each}
        </div>
      {/if}
      {#each view.validationNotes as note}
        <p class="hint">• {note}</p>
      {/each}
    </section>

    <section class="card" data-testid="publish-token-section">
      <div class="section-title">توکن‌ها در کیف کلید سیستم</div>
      <div class="token-grid">
        <button
          class="pill pick"
          class:active-pick={platformDraft === 'modrinth'}
          onclick={() => (platformDraft = 'modrinth')}
          data-testid="publish-pick-modrinth"
        >Modrinth</button>
        <button
          class="pill pick"
          class:active-pick={platformDraft === 'curseforge'}
          onclick={() => (platformDraft = 'curseforge')}
          data-testid="publish-pick-curseforge"
        >CurseForge</button>
        <span class="pill" class:ok={selectedTokenPresent} data-testid="publish-token-status">
          {selectedTokenPresent ? 'توکن ذخیره شده' : 'توکن ذخیره نشده'}
        </span>
      </div>
      <div class="row wrap">
        <input
          class="token-input ltr mono"
          type="password"
          autocomplete="off"
          placeholder="توکن API را بچسبان"
          bind:value={tokenDraft}
          data-testid="publish-token-input"
        />
        <button class="btn primary small" onclick={saveToken} disabled={working !== null || !tokenDraft.trim()} data-testid="publish-token-save">
          <Icon name="save" size={12} /> ذخیره در کیف کلید
        </button>
        <button class="btn small" onclick={clearToken} disabled={working !== null || !selectedTokenPresent} data-testid="publish-token-clear">
          <Icon name="trash" size={12} /> پاک کردن
        </button>
      </div>
      <p class="hint">
        توکن مستقیم به کیف کلید سیستم می‌ره و بعد از ذخیره از حافظهٔ صفحه پاک می‌شه؛ توی پاسخ‌ها و لاگ‌ها فقط «ذخیره شده/نشده» دیده می‌شه.
      </p>
    </section>

    <section class="card" data-testid="publish-dryrun-section">
      <div class="section-title">پیش‌نمایش انتشار (Dry run)</div>
      <p class="hint">قبل از هر آپلودی، payload و چک‌سام رو ببین و اعتبارسنجی کن؛ آپلود واقعی جای دیگه‌ای قائم به همین اعتبارسنجیه.</p>
      <div class="row wrap">
        <button class="btn small" onclick={() => dryRun('modrinth')} disabled={working !== null} data-testid="publish-dryrun-modrinth">
          <Icon name="check" size={12} /> چک payload Modrinth
        </button>
        <button class="btn small" onclick={() => dryRun('curseforge')} disabled={working !== null} data-testid="publish-dryrun-curseforge">
          <Icon name="check" size={12} /> چک payload CurseForge
        </button>
        {#if view.lastDryRun}
          <span class="pill" class:ok={view.lastDryRun.ok} data-testid="publish-dryrun-result">
            {view.lastDryRun.platform} · {view.lastDryRun.ok ? 'معتبر' : 'نامعتبر'} · {view.lastDryRun.payloadHash}
          </span>
        {/if}
      </div>
      <div class="payload-grid">
        <div>
          <div class="tiny-label">payload Modrinth</div>
          <pre class="payload ltr mono" data-testid="publish-payload-modrinth">{view.modrinthPayloadJson}</pre>
        </div>
        <div>
          <div class="tiny-label">payload CurseForge</div>
          <pre class="payload ltr mono" data-testid="publish-payload-curseforge">{view.curseforgePayloadJson}</pre>
        </div>
      </div>
    </section>

    <section class="card" data-testid="publish-changelog-section">
      <div class="section-title">چنجلاگ (Keep a Changelog)</div>
      <pre class="changelog ltr mono" data-testid="publish-changelog">{view.changelogMd}</pre>
    </section>

    <section class="card" data-testid="publish-upload-section">
      <div class="section-title">آپلود با تأیید صریح</div>
      <p class="hint">
        آپلود فقط وقتی انجام می‌شه که payload معتبر باشه، jar ساخته شده باشه، توکن توی کیف کلید باشه و این تیک رو خودت بزنی.
        برای CurseForge آپلود مستقیم به شناسهٔ پروژه نیاز داره؛ payload آماده رو می‌تونی دستی هم آپلود کنی.
      </p>
      <label class="check-row">
        <input type="checkbox" bind:checked={confirmUpload} data-testid="publish-confirm" />
        صریحاً تأیید می‌کنم که این payload و فایل jar باید به حساب انتخاب‌شده فرستاده بشن.
      </label>
      <div class="row wrap">
        <button
          class="btn primary small"
          onclick={upload}
          disabled={!confirmUpload || working !== null || !previewOk}
          data-testid="publish-upload"
        >
          <Icon name="upload" size={12} /> آپلود به {platformDraft === 'modrinth' ? 'Modrinth' : 'CurseForge'}
        </button>
        {#if !confirmUpload}
          <span class="pill warn" data-testid="publish-confirm-needed">بدون تیک تأیید هیچ آپلودی انجام نمی‌شه</span>
        {/if}
      </div>
      {#if view.lastUpload}
        <p class="hint" data-testid="publish-last-upload">
          آخرین تلاش: {view.lastUpload.platform} · {view.lastUpload.status} · {view.lastUpload.messageFa}
        </p>
      {/if}
    </section>

    <section class="card" data-testid="publish-screenshot-section">
      <div class="section-title">اسکرین‌شات از پیش‌نمایش</div>
      <p class="hint">از صحنهٔ سه‌بعدی همین صفحه یه PNG واقعی می‌گیره و کنار پروژه ذخیره می‌کنه تا برای صفحهٔ انتشار استفاده کنی.</p>
      <div class="row wrap">
        <button class="btn small" onclick={captureFromPreview} disabled={working !== null} data-testid="publish-screenshot">
          <Icon name="texture" size={12} /> گرفتن اسکرین‌شات از پیش‌نمایش
        </button>
        {#if view.screenshotPath}
          <span class="pill ltr mono" data-testid="publish-screenshot-path">{view.screenshotPath}</span>
        {/if}
      </div>
      {#if message}
        <p class="result" class:err={lastOk === false} data-testid="publish-message">{message}</p>
      {/if}
    </section>
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(150,200,255,0.15); color: #a9d1ff; flex: 0 0 auto; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 10.8px; line-height: 1.7; color: var(--muted); }
  .pills { display: flex; flex-wrap: wrap; gap: 5px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 10px; white-space: nowrap; }
  .pill.ok { border-color: rgba(95,220,140,0.4); color: #8ff0b4; }
  .pill.warn { border-color: rgba(255,198,109,0.4); color: #ffc98a; }
  .pill.danger { border-color: rgba(255,130,110,0.45); color: #ffb0a0; }
  .meta-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 5px; }
  .meta-grid > div { display: flex; flex-direction: column; gap: 2px; padding: 6px; border-radius: 8px; background: rgba(0,0,0,0.16); border: 1px solid rgba(255,255,255,0.06); font-size: 9.5px; color: var(--muted); }
  .meta-grid strong { font-size: 10.5px; color: var(--text); font-weight: 600; overflow-wrap: anywhere; }
  .issues { display: flex; flex-direction: column; gap: 4px; }
  .issue-line { display: flex; align-items: center; gap: 5px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,110,110,0.4); background: rgba(255,110,110,0.08); color: #ffb0b0; font-size: 10px; }
  .token-grid { display: flex; flex-wrap: wrap; gap: 5px; align-items: center; }
  .pill.pick { cursor: pointer; font-family: inherit; }
  .pill.active-pick { border-color: rgba(110,224,200,0.45); color: #9df0e0; background: rgba(110,224,200,0.08); }
  .token-input { flex: 1 1 180px; min-width: 0; padding: 6px 8px; border-radius: 9px; border: 1px solid var(--border); background: rgba(0,0,0,0.25); color: var(--text); font-size: 11px; }
  .row { display: flex; align-items: center; gap: 6px; }
  .row.wrap { flex-wrap: wrap; }
  .small { font-size: 10.5px; }
  .payload-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; }
  .tiny-label { font-size: 9.5px; color: var(--muted); margin-bottom: 3px; }
  .payload, .changelog { margin: 0; padding: 8px; border-radius: 9px; background: rgba(0,0,0,0.28); border: 1px solid rgba(255,255,255,0.06); font-size: 8.5px; line-height: 1.55; direction: ltr; text-align: left; max-height: 170px; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; }
  .changelog { max-height: 150px; }
  .check-row { display: flex; align-items: flex-start; gap: 6px; font-size: 10.5px; line-height: 1.65; color: var(--text); }
  .result { margin: 0; font-size: 10.8px; line-height: 1.7; color: #8ff0b4; }
  .result.err { color: #ffb0a0; }
  .section-title { font-size: 12px; font-weight: 700; }
  @media (max-width: 1100px) { .meta-grid { grid-template-columns: 1fr 1fr; } .payload-grid { grid-template-columns: 1fr; } }
</style>
