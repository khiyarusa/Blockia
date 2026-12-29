<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import Icon from './Icon.svelte';

  let prompt = $state('بلوک اخگر رو روشن‌تر کن');
  let showKey = $state(false);
  let showLog = $state(true);
  let busy = $state<'' | 'run' | 'demo' | 'key' | 'confirm' | 'loop'>('');
  let baseUrl = $state('https://api.openai.com/v1/chat/completions');
  let model = $state('DeepSeek V4.1 Flash 1214 (free)');
  let apiKey = $state('');
  let keyNotice = $state<{ ok: boolean; text: string } | null>(null);

  const agent = $derived(app.snapshot?.agent ?? null);
  const checklist = $derived(agent?.checklist ?? []);
  const toolLog = $derived(agent?.toolLog ?? []);
  const pending = $derived(agent?.pendingProposal ?? null);
  const running = $derived(agent?.running ?? false);
  const fixLoop = $derived(agent?.fixLoop ?? null);

  function fa(n: number): string {
    return n.toLocaleString('fa-IR', { maximumFractionDigits: 1 });
  }

  function hostOf(url: string): string {
    return url.replace(/^https?:\/\//, '').split('/')[0] || 'unset';
  }

  async function runDemo() {
    if (busy || running) return;
    busy = 'demo';
    try {
      const res = await api.agentDemo();
      app.handleFocus(res.snapshot);
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      app.notify('error', 'اجرای نمونه شروع نشد.', String(err));
    } finally {
      busy = '';
    }
  }

  async function send() {
    if (busy || running) return;
    if (!agent?.keyPresent) {
      app.notify('info', 'اول کلید API خودت رو توی بخش کلید بذار؛ یا «اجرای نمونه» رو بزن.');
      showKey = true;
      return;
    }
    if (!prompt.trim()) return;
    busy = 'run';
    try {
      const res = await api.agentRun({ prompt: prompt.trim(), costCapCents: null });
      app.handleFocus(res.snapshot);
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      app.handleFocus(await api.snapshot());
      app.notify('error', 'ارتباط با دستیار قطع شد.', String(err));
    } finally {
      busy = '';
    }
  }

  async function runFixLoop() {
    if (busy || running) return;
    if (!agent?.keyPresent) {
      app.notify('info', 'برای حلقهٔ رفع خطا اول کلید API خودت رو توی بخش کلید بذار.');
      showKey = true;
      return;
    }
    busy = 'loop';
    try {
      const res = await api.agentFixLoop({
        prompt: prompt.trim() || null,
        maxIterations: 3,
        maxSpendCents: 60,
        exportDir: null,
        timeoutSecs: 240
      });
      app.handleFocus(res.snapshot);
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      app.handleFocus(await api.snapshot());
      app.notify('error', 'حلقهٔ رفع خطا شروع نشد.', String(err));
    } finally {
      busy = '';
    }
  }

  async function stop() {
    try {
      const res = await api.agentStop();
      app.handleFocus(res.snapshot);
      app.notify('info', res.messageFa);
    } catch (err) {
      app.notify('error', 'توقف انجام نشد.', String(err));
    }
  }

  async function saveKey() {
    busy = 'key';
    keyNotice = null;
    try {
      const res = await api.agentSetKey({ apiKey: apiKey.trim(), model: model.trim(), baseUrl: baseUrl.trim() });
      keyNotice = { ok: res.ok, text: res.messageFa };
      if (res.ok) apiKey = '';
      app.handleFocus(await api.snapshot());
    } catch (err) {
      keyNotice = { ok: false, text: String(err) };
    } finally {
      busy = '';
    }
  }

  async function clearKey() {
    busy = 'key';
    keyNotice = null;
    try {
      const res = await api.agentClearKey();
      keyNotice = { ok: res.ok, text: res.messageFa };
      apiKey = '';
      app.handleFocus(await api.snapshot());
    } catch (err) {
      keyNotice = { ok: false, text: String(err) };
    } finally {
      busy = '';
    }
  }

  async function confirmPending() {
    if (busy) return;
    busy = 'confirm';
    try {
      const res = await api.agentConfirm();
      app.handleFocus(res.snapshot);
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      app.notify('error', 'تأیید انجام نشد.', String(err));
    } finally {
      busy = '';
    }
  }

  async function rejectPending() {
    if (busy) return;
    busy = 'confirm';
    try {
      const res = await api.agentReject();
      app.handleFocus(res.snapshot);
      app.notify('info', res.messageFa);
    } catch (err) {
      app.notify('error', 'رد پیشنهاد انجام نشد.', String(err));
    } finally {
      busy = '';
    }
  }
</script>

<div class="panel-body">
  {#if agent}
    <div class="status-card">
      <div class="row wrap">
        <span class="pill accent"><Icon name="agent" size={12} /> دستیار</span>
        {#if agent.keyPresent}
          <span class="pill ok"><Icon name="check" size={11} /> کلید در کیف کلید سیستم</span>
        {:else}
          <span class="pill"><Icon name="info" size={11} /> بدون کلید</span>
        {/if}
        {#if agent.keyringOk}
          <span class="pill ok">کیف کلید آماده</span>
        {:else}
          <span class="pill warn"><Icon name="warning" size={11} /> کیف کلید سیستم در دسترس نیست</span>
        {/if}
      </div>
      <div class="meta-grid">
        <div>
          <span class="tiny-label">مدل</span>
          <span class="ltr mono value ellipsis" title={agent.model}>{agent.model}</span>
        </div>
        <div>
          <span class="tiny-label">سرویس</span>
          <span class="ltr mono value ellipsis" title={agent.endpointHost}>{agent.endpointHost}</span>
        </div>
      </div>
      <div class="cost-row" data-testid="agent-cost">
        <div class="cost-head">
          <span>هزینهٔ این نشست</span>
          <span class="ltr mono">{fa(agent.sessionCostCents)} / {fa(agent.costCapCents)} سنت</span>
        </div>
        <div class="meter" role="progressbar" aria-valuemin={0} aria-valuemax={agent.costCapCents} aria-valuenow={agent.sessionCostCents}>
          <span style:width={`${Math.min(100, agent.costCapCents > 0 ? (agent.sessionCostCents / agent.costCapCents) * 100 : 0)}%`}></span>
        </div>
      </div>
    </div>

    <div class="prompt-card">
      <label for="agent-prompt">چی برات بسازم یا عوض کنم؟</label>
      <textarea
        id="agent-prompt"
        class="textarea"
        rows="2"
        bind:value={prompt}
        placeholder="مثلاً: بلوک اخگر رو روشن‌تر کن"
        data-testid="agent-prompt"
        onkeydown={(e) => {
          if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            send();
          }
        }}
      ></textarea>
      <div class="row wrap">
        <button
          class="btn primary small"
          onclick={send}
          disabled={busy !== '' || running || !agent.keyPresent}
          data-testid="agent-run"
        >
          {#if busy === 'run'}
            <span class="spin tiny"></span>
            در حال کار…
          {:else}
            <Icon name="agent" size={13} />
            بفرست
          {/if}
        </button>
        <button class="btn small" onclick={runDemo} disabled={busy !== '' || running} data-testid="agent-demo">
          {#if busy === 'demo'}
            <span class="spin tiny"></span>
            در حال اجرا…
          {:else}
            <Icon name="sparkle" size={13} />
            اجرای نمونه
          {/if}
        </button>
        {#if running}
          <button class="btn small danger" onclick={stop} data-testid="agent-stop">
            <Icon name="close" size={13} />
            توقف فوری
          </button>
        {/if}
      </div>
      <p class="hint">
        اجرای نمونه بدون کلید هم کار می‌کنه و همون مسیر ابزارها و تاریخچهٔ دستیار رو نشون می‌ده.
      </p>
    </div>

    {#if fixLoop}
      <div class="list-card" data-testid="agent-fix-loop">
        <div class="card-head">
          <span class="card-title"><Icon name="wrench" size={13} /> حلقهٔ ساخت، تست و رفع خطا</span>
          <span class="faint">{fixLoop.success ? 'پاس شد' : fixLoop.active ? 'در حال اجرا' : 'آماده'}</span>
        </div>
        <div class="meta-grid">
          <div>
            <span class="tiny-label">دورها</span>
            <span class="value" data-testid="agent-fix-loop-bounds">{fa(fixLoop.iteration)} از {fa(fixLoop.maxIterations)} دور</span>
          </div>
          <div>
            <span class="tiny-label">سقف هزینهٔ این کار</span>
            <span class="value"><span class="ltr mono">{fa(fixLoop.spendCents)} / {fa(fixLoop.maxSpendCents)} سنت</span></span>
          </div>
        </div>
        <p class="hint">{fixLoop.phaseLabelFa}</p>
        <p class="hint">
          اول خروجی و jar ساخته می‌شه، بعد سرور واقعی Fabric بالا میاد و همهٔ بررسی‌ها چک می‌شن؛ اگه خطا بود دستیار فقط از روی لاگ اصلاح پیشنهاد می‌ده و دوباره تست می‌گیره. موفقیت فقط با پاس شدن تست واقعی سرور قبول می‌شه.
        </p>
        {#if fixLoop.summaryFa}
          <p class="summary" data-testid="agent-fix-loop-summary">{fixLoop.summaryFa}</p>
        {/if}
        {#if fixLoop.lastLogLines.length > 0}
          <pre class="ltr mono hint" data-testid="agent-fix-loop-log">{fixLoop.lastLogLines.slice(-8).join('\n')}</pre>
        {/if}
        <div class="row wrap">
          <button
            class="btn primary small"
            onclick={runFixLoop}
            disabled={busy !== '' || running || !agent.keyPresent}
            data-testid="agent-fix-loop-run"
          >
            {#if busy === 'loop'}
              <span class="spin tiny"></span>
              در حال ساخت و تست…
            {:else}
              <Icon name="wrench" size={13} />
              بساز، تست کن و خطا رو درست کن
            {/if}
          </button>
        </div>
      </div>
    {/if}

    {#if pending}
      <div class="confirm-card" data-testid="agent-confirm-card">
        <div class="row">
          <span class="pill warn"><Icon name="warning" size={11} /> نیاز به تأیید تو</span>
          <span class="grow"></span>
          <span class="faint">{pending.action === 'export' ? 'خروجی' : `${fa(pending.commands.length)} تغییر`}</span>
        </div>
        <p class="summary">{pending.summaryFa}</p>
        {#if pending.commands.length > 0}
          <ul class="cmd-list">
            {#each pending.commands.slice(0, 6) as c (JSON.stringify(c))}
              <li class="ltr mono">{c.cmd}</li>
            {/each}
          </ul>
        {/if}
        <div class="row">
          <button class="btn primary small grow" onclick={confirmPending} disabled={busy !== ''} data-testid="agent-confirm">
            <Icon name="check" size={13} />
            تأیید و انجام
          </button>
          <button class="btn small" onclick={rejectPending} disabled={busy !== ''} data-testid="agent-reject">نه، بی‌خیال</button>
        </div>
      </div>
    {/if}

    {#if checklist.length > 0}
      <div class="list-card" data-testid="agent-checklist">
        <div class="card-head">
          <span class="card-title"><Icon name="check" size={13} /> کارهای این اجرا</span>
          <span class="faint">{fa(checklist.filter((c) => c.done).length)} از {fa(checklist.length)}</span>
        </div>
        <div class="check-list">
          {#each checklist as item (item.id)}
            <div class="check-row" class:done={item.done} class:active={item.active}>
              <span class="mark">
                {#if item.active && !item.done}
                  <span class="spin tiny"></span>
                {:else if item.done}
                  <Icon name="check" size={11} />
                {:else}
                  <span class="dot-empty"></span>
                {/if}
              </span>
              <span class="grow">{item.labelFa}</span>
            </div>
          {/each}
        </div>
      </div>
    {/if}

    {#if agent.message}
      <div class="message-card" data-testid="agent-message">
        <Icon name="agent" size={14} />
        <p>{agent.message}</p>
      </div>
    {/if}

    <div class="list-card">
      <button class="card-head expander" onclick={() => (showLog = !showLog)} aria-expanded={showLog} data-testid="agent-tool-log-toggle">
        <span class="card-title"><Icon name="history" size={13} /> ثبت کارها (Audit)</span>
        <span class="row">
          <span class="faint">{fa(toolLog.length)} کار</span>
          <Icon name={showLog ? 'chevron' : 'chevron'} size={12} />
        </span>
      </button>
      {#if showLog}
        {#if toolLog.length === 0}
          <p class="hint">هنوز کاری انجام نشده. «اجرای نمونه» رو بزن تا زنده ببینی چی کار می‌کنه.</p>
        {:else}
          <div class="tool-list" data-testid="agent-tool-log" data-audit="true">
            {#each toolLog.slice().reverse() as entry, i (i)}
              <div class="tool-row">
                <span class="tool-status" class:ok={entry.ok} class:fail={!entry.ok}>
                  <Icon name={entry.ok ? 'check' : 'warning'} size={10} />
                </span>
                <div class="grow">
                  <div class="tool-head">
                    <span>{entry.labelFa}</span>
                    <span class="ltr mono faint">{entry.tool}</span>
                  </div>
                  <div class="tool-detail">{entry.detailFa}</div>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      {/if}
    </div>

    {#if agent.lastError}
      <p class="error-line"><Icon name="warning" size={12} /> {agent.lastError}</p>
    {/if}

    <div class="key-card">
      <button class="card-head expander" onclick={() => (showKey = !showKey)} aria-expanded={showKey} data-testid="agent-key-toggle">
        <span class="card-title"><Icon name="shield" size={13} /> کلید API خودت</span>
        <Icon name="chevron" size={12} />
      </button>
      {#if showKey}
        <p class="hint">
          کلید فقط توی کیف کلید سیستم‌عامل ذخیره می‌شه و توی پروژه، لاگ یا خروجی نوشته نمی‌شه. هر درخواست از حساب خودت کم می‌شه.
        </p>
        <label for="agent-base-url">آدرس سرویس (OpenAI-compatible)</label>
        <input id="agent-base-url" class="input ltr mono" bind:value={baseUrl} data-testid="agent-key-url" />
        <label for="agent-model">نام مدل</label>
        <input id="agent-model" class="input ltr mono" bind:value={model} data-testid="agent-key-model" />
        <label for="agent-api-key">کلید API</label>
        <input
          id="agent-api-key"
          class="input ltr mono"
          type="password"
          bind:value={apiKey}
          placeholder={agent.keyPresent ? 'کلید ذخیره شده — برای عوض کردن، کلید تازه وارد کن' : 'sk-…'}
          autocomplete="off"
          data-testid="agent-key-input"
        />
        <div class="row wrap">
          <button class="btn primary small" onclick={saveKey} disabled={busy !== '' || !apiKey.trim()} data-testid="agent-key-save">
            ذخیرهٔ کلید
          </button>
          <button class="btn small" onclick={clearKey} disabled={busy !== '' || !agent.keyPresent} data-testid="agent-key-clear">
            حذف کلید
          </button>
        </div>
        {#if keyNotice}
          <p class="key-note" class:ok={keyNotice.ok} class:fail={!keyNotice.ok}>{keyNotice.text}</p>
        {/if}
        <p class="hint ltr mono">destination: {hostOf(baseUrl)}</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .panel-body {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 11px;
    height: 100%;
    min-height: 0;
    overflow-y: auto;
  }
  .status-card,
  .prompt-card,
  .confirm-card,
  .list-card,
  .message-card,
  .key-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 9px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(12, 18, 27, 0.62);
    min-width: 0;
  }
  .meta-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
    min-width: 0;
  }
  .meta-grid > div {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .tiny-label {
    font-size: 9px;
    color: var(--faint);
  }
  .value {
    font-size: 10px;
    color: var(--text-soft);
  }
  .cost-row {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .cost-head {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: 10px;
    color: var(--text-soft);
  }
  .meter {
    height: 5px;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.07);
    overflow: hidden;
  }
  .meter span {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: linear-gradient(90deg, var(--accent), var(--accent-2));
    transition: width var(--t-med) var(--ease);
  }
  label {
    font-size: 10.5px;
    color: var(--text-soft);
  }
  .textarea {
    width: 100%;
    resize: vertical;
    min-height: 52px;
    padding: 7px 9px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.55);
    color: var(--text);
    font-family: inherit;
    font-size: 12px;
    line-height: 1.7;
  }
  .textarea:focus,
  .input:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-soft);
  }
  .input {
    width: 100%;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.55);
    color: var(--text);
    font-size: 10.5px;
  }
  .summary {
    margin: 0;
    font-size: 11px;
    line-height: 1.7;
    color: var(--text-soft);
  }
  .cmd-list {
    margin: 0;
    padding: 4px 8px;
    list-style: none;
    border-radius: 8px;
    background: rgba(5, 9, 15, 0.45);
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 9.5px;
    color: var(--text-soft);
  }
  .card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .card-title {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-soft);
  }
  .expander {
    width: 100%;
    padding: 0;
    border: 0;
    background: transparent;
    text-align: start;
  }
  .check-list,
  .tool-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .check-row {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 5px 7px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
    font-size: 11px;
    color: var(--text-soft);
  }
  .check-row.done {
    color: var(--ok);
    border-color: rgba(102, 224, 176, 0.25);
    background: rgba(102, 224, 176, 0.06);
  }
  .check-row.active {
    border-color: rgba(255, 180, 84, 0.4);
    color: var(--accent);
  }
  .mark {
    width: 16px;
    height: 16px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.05);
    flex: 0 0 auto;
  }
  .dot-empty {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--faint);
  }
  .message-card {
    flex-direction: row;
    align-items: flex-start;
    gap: 7px;
    border-color: rgba(255, 180, 84, 0.25);
    background: rgba(255, 180, 84, 0.055);
    color: var(--accent);
  }
  .message-card p {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.75;
    color: var(--text);
  }
  .tool-row {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding: 5px 6px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.025);
    border: 1px solid var(--border);
    min-width: 0;
  }
  .tool-status {
    width: 17px;
    height: 17px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    flex: 0 0 auto;
    background: rgba(255, 255, 255, 0.05);
  }
  .tool-status.ok {
    color: var(--ok);
    background: rgba(102, 224, 176, 0.12);
  }
  .tool-status.fail {
    color: var(--danger);
    background: rgba(255, 107, 107, 0.12);
  }
  .tool-head {
    display: flex;
    justify-content: space-between;
    gap: 6px;
    font-size: 10.5px;
    color: var(--text);
  }
  .tool-detail {
    font-size: 9.8px;
    line-height: 1.55;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .error-line {
    margin: 0;
    display: flex;
    align-items: flex-start;
    gap: 5px;
    font-size: 10.5px;
    color: var(--danger);
    overflow-wrap: anywhere;
  }
  .key-note {
    margin: 0;
    font-size: 10.5px;
    line-height: 1.6;
    color: var(--danger);
  }
  .key-note.ok {
    color: var(--ok);
  }
  .key-note.fail {
    color: var(--danger);
  }
  .hint {
    margin: 0;
    font-size: 10px;
    line-height: 1.65;
    color: var(--muted);
  }
</style>
