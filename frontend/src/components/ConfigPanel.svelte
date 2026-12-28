<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    ConfigKeyFieldUpdate,
    ConfigKeyNode,
    ConfigSide,
    ConfigValueType,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const TYPES: { id: ConfigValueType; label: string; hint: string }[] = [
    { id: 'bool', label: 'درست / نادرست', hint: 'مثل کلید روشن/خاموش؛ توی فایل true یا false ذخیره می‌شه.' },
    { id: 'int', label: 'عدد صحیح', hint: 'عدد کامل بین کمترین و بیشترین؛ عدد اعشاری قبول نمی‌شه.' },
    { id: 'float', label: 'عدد اعشاری', hint: 'مثل 0.5؛ بین کمترین و بیشترین محدود می‌شه.' },
    { id: 'string', label: 'متن', hint: 'یه متن کوتاه حداکثر ۱۲۸ حرف؛ محدودهٔ عددی نداره.' }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newKey = $state('');
  let newType = $state<ConfigValueType>('float');
  let createError = $state<string | null>(null);

  let keyDraft = $state('');
  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let commentFaDraft = $state('');
  let commentEnDraft = $state('');
  let typeDraft = $state<ConfigValueType>('float');
  let defaultDraft = $state('');
  let minDraft = $state(0);
  let maxDraft = $state(1);
  let sideDraft = $state<ConfigSide>('common');
  let restartDraft = $state(false);

  const keys = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'config_key' }> => n.kind === 'config_key')
  );
  const configKey = $derived.by<ConfigKeyNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'config_key') return sel;
    return keys[0] ?? null;
  });
  const preview = $derived(configKey ? app.snapshot?.configPreview?.[configKey.uuid] ?? null : null);
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!configKey || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === configKey.uuid);
  });
  const typeMeta = $derived(TYPES.find((t) => t.id === typeDraft) ?? TYPES[0]);
  const usesRange = $derived(typeDraft === 'int' || typeDraft === 'float');

  function syncFrom(c: ConfigKeyNode | null) {
    if (!c) return;
    untrack(() => {
      keyDraft = c.key;
      nameFaDraft = c.nameFa;
      nameEnDraft = c.nameEn;
      commentFaDraft = c.commentFa;
      commentEnDraft = c.commentEn;
      typeDraft = c.valueType;
      defaultDraft = c.defaultValue;
      minDraft = c.minValue;
      maxDraft = c.maxValue;
      sideDraft = c.side;
      restartDraft = c.requiresRestart;
    });
  }

  $effect(() => {
    const uuid = configKey?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(configKey);
  });

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !configKey) return null;
    return {
      code: 'config.command',
      severity: 'error',
      nodeUuid: configKey.uuid,
      path: '',
      field: local.field ?? '',
      messageFa: local.message,
      technical: '',
      fix: null
    } as ValidationIssue;
  }

  function issuesFor(field: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field === field || i.field.startsWith(field + '.'));
    const local = localIssue();
    if (
      local &&
      (local.field === field || local.field.startsWith(field + '.')) &&
      !out.some((i) => i.messageFa === local.messageFa)
    ) {
      out.push(local);
    }
    return out;
  }

  async function setField(update: ConfigKeyFieldUpdate) {
    if (!configKey) return;
    const outcome = await app.runCommand({ cmd: 'SetConfigKeyField', uuid: configKey.uuid, update });
    if (!outcome) syncFrom(configKey);
    return outcome;
  }

  async function commitText(
    field: 'nameFa' | 'nameEn' | 'commentFa' | 'commentEn' | 'defaultValue',
    value: string
  ) {
    if (!configKey) return;
    const v = value.trim();
    if (v !== configKey[field]) await setField({ field, value: v } as ConfigKeyFieldUpdate);
  }

  async function commitKeyName() {
    if (!configKey) return;
    const v = keyDraft.trim();
    if (v === configKey.key) return;
    await setField({ field: 'key', value: v });
  }

  async function commitType(value: ConfigValueType) {
    typeDraft = value;
    if (configKey && value !== configKey.valueType) await setField({ field: 'valueType', value });
  }

  async function commitNumber(field: 'minValue' | 'maxValue', raw: string) {
    if (!configKey) return;
    const parsed = Number(raw);
    if (!Number.isFinite(parsed)) return;
    if (parsed !== configKey[field]) await setField({ field, value: parsed });
  }

  async function commitSide(value: ConfigSide) {
    sideDraft = value;
    if (configKey && value !== configKey.side) await setField({ field: 'side', value });
  }

  async function commitRestart(value: boolean) {
    restartDraft = value;
    if (configKey && value !== configKey.requiresRestart) {
      await setField({ field: 'requiresRestart', value });
    }
  }

  async function createKey() {
    createError = null;
    const key = newKey.trim();
    if (!key) {
      createError = 'اول یه کلید انگلیسی مثل ember_glow بنویس.';
      return;
    }
    const outcome = await app.runCommand({
      cmd: 'CreateConfigKey',
      key,
      nameFa: newFa.trim() || 'تنظیم تازه',
      nameEn: newEn.trim() || 'New Setting',
      valueType: newType
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن تنظیم نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'config');
    newFa = '';
    newEn = '';
    newKey = '';
    creating = false;
  }

  async function removeKey() {
    if (!configKey) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: configKey.uuid });
    if (outcome) {
      app.notify('info', 'تنظیم حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = keys.find((k) => k.uuid !== configKey.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
</script>

{#if !configKey}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="config" size={38} /></div>
      <h3>هنوز تنظیمی نساختی</h3>
      <p>
        کلید تنظیم بساز تا مود یه فایل کانفیگ تمیز با مقدار پیش‌فرض و محدودهٔ مشخص داشته باشه و یه صفحهٔ ساده هم داخل بازی
        برای عوض کردنش باز بشه.
      </p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-config-key">
        <Icon name="plus" size={14} /> تنظیم تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="config-create-card">
          <div class="two-col">
            <div class="field"><label for="new-config-key-fa">اسم فارسی</label><input id="new-config-key-fa" class="input" bind:value={newFa} data-testid="new-config-key-fa" placeholder="درخشش اخگر" /></div>
            <div class="field"><label for="new-config-key-en">اسم انگلیسی</label><input id="new-config-key-en" class="input ltr" bind:value={newEn} data-testid="new-config-key-en" placeholder="Ember Glow" /></div>
          </div>
          <div class="two-col">
            <div class="field"><label for="new-config-key-key">کلید انگلیسی</label><input id="new-config-key-key" class="input ltr mono" bind:value={newKey} data-testid="new-config-key-key" placeholder="ember_glow" /></div>
            <div class="field">
              <label for="new-config-key-type">نوع</label>
              <select id="new-config-key-type" class="select" bind:value={newType} data-testid="new-config-key-type">
                {#each TYPES as t (t.id)}<option value={t.id}>{t.label}</option>{/each}
              </select>
            </div>
          </div>
          {#if createError}<div class="field-error" data-testid="config-create-error"><Icon name="warning" size={12} /> {createError}</div>{/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createKey} disabled={app.busy} data-testid="create-config-key-submit"><Icon name="check" size={13} /> بساز</button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="config-panel" data-testid="config-section">
    <header class="cfg-head">
      <div class="row">
        <span class="c-ico"><Icon name="config" size={15} /></span>
        <div class="grow">
          <h3>تنظیم {configKey.nameFa || configKey.nameEn || configKey.key}</h3>
          <div class="ltr mono faint tiny">{configKey.key}</div>
        </div>
        <button class="btn small" onclick={() => (creating = !creating)} data-testid="config-new"><Icon name="plus" size={13} /> تنظیم تازه</button>
        <button class="icon-btn danger" onclick={removeKey} aria-label="حذف تنظیم" data-testid="config-delete"><Icon name="trash" size={14} /></button>
      </div>
      <div class="cfg-pills">
        <span class="pill accent">{preview?.typeLabelFa ?? typeMeta.label}</span>
        <span class="pill">{preview?.rangeLabelFa}</span>
        <span class="pill">{sideDraft === 'common' ? 'مشترک' : 'فقط بازیکن'}</span>
        <span class="pill">{restartDraft ? 'نیاز به ری‌استارت' : 'بدون ری‌استارت'}</span>
      </div>
    </header>

    <section class="card key-tabs-card">
      <div class="section-title">کلیدهای تنظیمات</div>
      <div class="key-tabs">
        {#each keys as k (k.uuid)}
          <button
            class="key-tab"
            class:active={k.uuid === configKey.uuid}
            data-testid="config-key-row"
            data-key={k.key}
            onclick={() => app.select(k.uuid, 'config')}
          >
            <span>{k.nameFa || k.nameEn || k.key}</span>
            <code class="ltr mono faint tiny">{k.key}</code>
          </button>
        {/each}
      </div>
    </section>

    {#if creating}
      <div class="create-card" data-testid="config-create-card">
        <div class="two-col">
          <div class="field"><label for="new-config-key-fa">اسم فارسی</label><input id="new-config-key-fa" class="input" bind:value={newFa} data-testid="new-config-key-fa" /></div>
          <div class="field"><label for="new-config-key-en">اسم انگلیسی</label><input id="new-config-key-en" class="input ltr" bind:value={newEn} data-testid="new-config-key-en" /></div>
        </div>
        <div class="two-col">
          <div class="field"><label for="new-config-key-key">کلید انگلیسی</label><input id="new-config-key-key" class="input ltr mono" bind:value={newKey} data-testid="new-config-key-key" /></div>
          <div class="field">
            <label for="new-config-key-type">نوع</label>
            <select id="new-config-key-type" class="select" bind:value={newType} data-testid="new-config-key-type">
              {#each TYPES as t (t.id)}<option value={t.id}>{t.label}</option>{/each}
            </select>
          </div>
        </div>
        {#if createError}<div class="field-error" data-testid="config-create-error"><Icon name="warning" size={12} /> {createError}</div>{/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createKey} disabled={app.busy} data-testid="create-config-key-submit"><Icon name="check" size={13} /> بساز</button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}

    {#if localIssue()}<div class="field-error" data-testid="config-command-error"><Icon name="warning" size={12} /> {localIssue()?.messageFa}</div>{/if}

    <section class="card preview-card" data-testid="config-preview-section">
      <div class="section-title">پیش‌نمایش فایل کانفیگ و صفحهٔ بازی</div>
      <div class="pv-grid">
        <div><span class="pv-k">کلید:</span> <span class="ltr mono">{configKey.key}</span></div>
        <div><span class="pv-k">نوع:</span> {preview?.typeLabelFa}</div>
        <div><span class="pv-k">پیش‌فرض:</span> <span class="ltr mono">{preview?.defaultLabelFa}</span></div>
        <div><span class="pv-k">محدوده:</span> {preview?.rangeLabelFa}</div>
        <div><span class="pv-k">سمت:</span> {preview?.sideLabelFa}</div>
        <div><span class="pv-k">ری‌استارت:</span> {preview?.restartLabelFa}</div>
        <div><span class="pv-k">کلید زبان:</span> <span class="ltr mono faint">{preview?.labelKey}</span></div>
        <div><span class="pv-k">توضیح:</span> {commentFaDraft || commentEnDraft || '—'}</div>
      </div>
      {#if (preview?.warningsFa ?? []).length > 0}
        <div class="warn-box" data-testid="config-warnings">
          {#each preview?.warningsFa ?? [] as w (w)}<div><Icon name="warning" size={12} /> {w}</div>{/each}
        </div>
      {/if}
      <div class="screen-card" data-testid="config-screen-preview">
        <div class="screen-title"><Icon name="config" size={13} /> /blockia_config — {preview?.labelKey?.includes('.') ? 'تنظیمات' : ''}</div>
        {#each preview?.screenLines ?? [] as line (line)}<div class="screen-line">{line}</div>{/each}
      </div>
      <details class="json-details" open>
        <summary>فایل کانفیگ (config/{modId}.json)</summary>
        <pre class="json-preview ltr mono" data-testid="config-json-preview">{preview?.jsonPreview}</pre>
        <pre class="json-preview ltr mono" data-testid="config-defaults-json-preview">{preview?.defaultsJsonPreview}</pre>
      </details>
    </section>

    <section class="card" data-testid="config-key-section">
      <div class="section-title">کلید و عنوان</div>
      <div class="two-col">
        <div class="field">
          <label for="config-key">کلید انگلیسی (فقط a-z، 0-9 و _)</label>
          <input id="config-key" class="input ltr mono" bind:value={keyDraft} onchange={commitKeyName} data-testid="config-key" />
          {#each issuesFor('key') as e (e.code + e.messageFa)}<div class="field-error" data-testid="config-key-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>{/each}
        </div>
        <div class="field"><label for="config-name-en">اسم انگلیسی</label><input id="config-name-en" class="input ltr" bind:value={nameEnDraft} onchange={() => commitText('nameEn', nameEnDraft)} data-testid="config-name-en" /></div>
        <div class="field">
          <label for="config-name-fa">اسم فارسی</label>
          <input id="config-name-fa" class="input" bind:value={nameFaDraft} onchange={() => commitText('nameFa', nameFaDraft)} data-testid="config-name-fa" />
          {#each issuesFor('nameFa') as e (e.code + e.messageFa)}<div class="field-error" data-testid="config-name-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>{/each}
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="config-comment-fa">توضیح فارسی</label>
          <input id="config-comment-fa" class="input" bind:value={commentFaDraft} onchange={() => commitText('commentFa', commentFaDraft)} data-testid="config-comment-fa" />
          {#each issuesFor('commentFa') as e (e.code + e.messageFa)}<div class="field-error" data-testid="config-comment-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>{/each}
        </div>
        <div class="field"><label for="config-comment-en">توضیح انگلیسی</label><input id="config-comment-en" class="input ltr" bind:value={commentEnDraft} onchange={() => commitText('commentEn', commentEnDraft)} data-testid="config-comment-en" /></div>
      </div>
    </section>

    <section class="card" data-testid="config-value-section">
      <div class="section-title">نوع، مقدار پیش‌فرض و محدوده</div>
      <div class="two-col">
        <div class="field">
          <label for="config-type">نوع مقدار</label>
          <select id="config-type" class="select" value={typeDraft} onchange={(e) => commitType((e.currentTarget as HTMLSelectElement).value as ConfigValueType)} data-testid="config-type">
            {#each TYPES as t (t.id)}<option value={t.id}>{t.label}</option>{/each}
          </select>
          <span class="hint">{typeMeta.hint}</span>
        </div>
        <div class="field">
          <label for="config-default">مقدار پیش‌فرض</label>
          <input id="config-default" class="input ltr mono" bind:value={defaultDraft} onchange={() => commitText('defaultValue', defaultDraft)} data-testid="config-default" />
          {#each issuesFor('defaultValue') as e (e.code + e.messageFa)}<div class="field-error" data-testid="config-default-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>{/each}
          {#each issuesFor('minValue') as e (e.code + e.messageFa)}<div class="field-error" data-testid="config-range-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>{/each}
        </div>
      </div>
      {#if usesRange}
        <div class="two-col">
          <div class="field"><label for="config-min">کمترین مقدار</label><input id="config-min" class="input" type="number" value={minDraft} onchange={(e) => commitNumber('minValue', (e.currentTarget as HTMLInputElement).value)} data-testid="config-min" /></div>
          <div class="field"><label for="config-max">بیشترین مقدار</label><input id="config-max" class="input" type="number" value={maxDraft} onchange={(e) => commitNumber('maxValue', (e.currentTarget as HTMLInputElement).value)} data-testid="config-max" /></div>
        </div>
      {/if}
      <div class="two-col">
        <div class="field">
          <label for="config-side">کدوم سمت استفاده می‌کنه؟</label>
          <select id="config-side" class="select" value={sideDraft} onchange={(e) => commitSide((e.currentTarget as HTMLSelectElement).value as ConfigSide)} data-testid="config-side">
            <option value="common">مشترک سرور و بازیکن</option>
            <option value="client">فقط سمت بازیکن</option>
          </select>
        </div>
        <label class="check-wrap">
          <input type="checkbox" checked={restartDraft} onchange={(e) => commitRestart((e.currentTarget as HTMLInputElement).checked)} data-testid="config-restart" />
          <span>برای اعمال شدن به ری‌استارت نیاز داره (توی صفحهٔ بازی هم نوشته می‌شه)</span>
        </label>
      </div>
    </section>

    <section class="card sync-card" data-testid="config-sync-note">
      <div class="section-title">فایل مشترک، صفحهٔ داخل بازی</div>
      <p>
        <strong>سرور</strong> موقع بالا اومدن فایل <span class="ltr mono">config/{modId}.json</span> رو می‌سازه یا می‌خونه؛ مقدارهای خارج از محدوده
        با یه هشدار توی لاگ به کمترین/بیشترین مقدار درست محدود می‌شن. <strong>بازیکن</strong> با دستور
        <span class="ltr mono">/blockia_config</span> صفحهٔ تنظیمات رو می‌بینه. کلیدهای حساس مثل توکن و رمز توی فایل کانفیگ قبول نمی‌شن.
      </p>
    </section>

    <section class="card" data-testid="config-export-section">
      <div class="section-title">فایل‌های خروجی تنظیمات</div>
      <div class="file-list">
        <code class="file-chip ltr mono">config/{modId}.json (ساخته می‌شه موقع اجرا)</code>
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/config/ModConfig.java</code>
        <code class="file-chip ltr mono">src/client/java/com/blockia/{modId}/client/ConfigScreen.java</code>
      </div>
    </section>
  </div>
{/if}

<style>
  .config-panel { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; }
  .create-card { display: grid; gap: 8px; margin-top: 10px; padding: 10px; border: 1px dashed var(--border-strong); border-radius: 12px; background: rgba(255,255,255,0.02); text-align: right; }
  .cfg-head { display: flex; flex-direction: column; gap: 8px; padding: 10px; border: 1px solid var(--border); border-radius: 14px; background: linear-gradient(145deg, rgba(120,220,180,0.1), rgba(255,209,102,0.05)); text-align: right; }
  .cfg-head h3 { margin: 0; font-size: 14px; }
  .c-ico { display: grid; place-items: center; width: 30px; height: 30px; border-radius: 10px; background: rgba(120,220,180,0.16); color: #c8ffe5; }
  .cfg-pills { display: flex; flex-wrap: wrap; gap: 6px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 11px; overflow-wrap: anywhere; }
  .pill.accent { border-color: rgba(120,220,180,0.45); color: #c8ffe5; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 10px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; }
  .section-title { font-size: 12.5px; font-weight: 700; }
  .hint { font-size: 11px; color: var(--muted); line-height: 1.7; }
  .two-col { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .field { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .field label { font-size: 11px; color: var(--muted); line-height: 1.5; }
  .field-error { display: flex; align-items: flex-start; gap: 4px; font-size: 11px; color: #ff8e8e; line-height: 1.6; overflow-wrap: anywhere; }
  .preview-card { background: linear-gradient(160deg, rgba(35, 50, 48, 0.65), rgba(22, 25, 30, 0.55)); }
  .pv-grid { display: grid; gap: 4px; font-size: 11.5px; line-height: 1.7; overflow-wrap: anywhere; }
  .pv-k { color: var(--muted); }
  .warn-box { padding: 7px 8px; border-radius: 10px; border: 1px solid rgba(255,198,109,0.32); background: rgba(255,198,109,0.06); font-size: 11px; line-height: 1.7; color: #f1e2c4; overflow-wrap: anywhere; }
  .screen-card { padding: 8px; border-radius: 10px; border: 1px solid rgba(120,220,180,0.3); background: rgba(6,18,14,0.5); font-size: 11px; }
  .screen-title { display: flex; align-items: center; gap: 5px; color: #c8ffe5; font-weight: 700; margin-bottom: 5px; }
  .screen-line { font-size: 10.5px; line-height: 1.7; color: #d8e8e1; overflow-wrap: anywhere; }
  .json-details summary { font-size: 11px; color: var(--muted); cursor: pointer; }
  .json-preview { margin: 5px 0 0; padding: 8px; max-height: 150px; overflow: auto; border-radius: 10px; background: rgba(8,6,14,0.6); border: 1px solid var(--border); font-size: 10.5px; line-height: 1.55; text-align: left; direction: ltr; white-space: pre-wrap; overflow-wrap: anywhere; word-break: break-word; max-width: 100%; }
  .check-wrap { display: flex; align-items: flex-start; gap: 6px; font-size: 11px; line-height: 1.6; color: var(--muted); padding-top: 18px; }
  .sync-card p { margin: 0; font-size: 11.5px; line-height: 1.8; color: var(--muted); overflow-wrap: anywhere; }
  .file-list { display: flex; flex-direction: column; gap: 4px; }
  .file-chip { padding: 5px 7px; border-radius: 8px; background: rgba(255,255,255,0.04); border: 1px solid var(--border); font-size: 10.5px; white-space: normal; overflow-wrap: anywhere; word-break: break-all; text-align: left; direction: ltr; max-width: 100%; }
  .row { display: flex; align-items: center; gap: 6px; }
  .grow { flex: 1 1 auto; min-width: 0; }
  .row.wrap { flex-wrap: wrap; }
  .key-tabs { display: flex; flex-wrap: wrap; gap: 5px; }
  .key-tab { display: inline-flex; align-items: center; gap: 5px; padding: 4px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.03); color: var(--muted); font-size: 11px; cursor: pointer; font-family: inherit; max-width: 100%; }
  .key-tab.active { border-color: rgba(120,220,180,0.55); background: rgba(120,220,180,0.14); color: #d8fff0; }
  .key-tab code { overflow-wrap: anywhere; }
  .btn.small { padding: 5px 9px; font-size: 11px; }
  @media (max-width: 720px) { .two-col { grid-template-columns: 1fr; } }
</style>
