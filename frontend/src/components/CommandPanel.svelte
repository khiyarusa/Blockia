<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    CommandActionKind,
    CommandArgKind,
    CommandArgument,
    CommandBranch,
    CommandFieldUpdate,
    CommandNode,
    CommandPermission,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const PERMISSIONS: { id: CommandPermission; label: string; hint: string }[] = [
    { id: 'all', label: 'همه بازیکن‌ها', hint: 'هر کسی می‌تونه اجراش کنه؛ برای دستورهای معمولی امن نیست.' },
    { id: 'moderators', label: 'گرداننده (OP ۱)', hint: 'فقط بازیکن‌هایی که حداقل سطح ۱ دارن.' },
    { id: 'gamemasters', label: 'گردانندهٔ بازی (OP ۲)', hint: 'پیش‌فرض امن؛ مثل بیشتر دستورهای خود بازی.' },
    { id: 'admins', label: 'مدیر (OP ۳)', hint: 'فقط مدیرهای سرور.' },
    { id: 'owners', label: 'مالک سرور (OP ۴)', hint: 'فقط مالک سرور.' }
  ];
  const KINDS: { id: CommandArgKind; label: string }[] = [
    { id: 'integer', label: 'عدد صحیح' },
    { id: 'string', label: 'متن کوتاه' },
    { id: 'player', label: 'بازیکن' },
    { id: 'item', label: 'آیتم' },
    { id: 'block_pos', label: 'مختصات بلوک' }
  ];
  const ACTIONS: { id: CommandActionKind; label: string; hint: string }[] = [
    { id: 'message', label: 'پیام بفرست', hint: 'پیام را برای اجراکننده می‌فرسته؛ می‌تونی از {اسم‌آرگومان} توی متن استفاده کنی.' },
    { id: 'sum', label: 'عددها رو جمع کن', hint: 'همهٔ آرگومان‌های عددی این شاخه رو جمع می‌کنه.' },
    { id: 'heal_player', label: 'سلامتی بازیکن رو پر کن', hint: 'سلامتی بازیکن آرگومان player رو کامل پر می‌کنه.' },
    { id: 'give_item', label: 'آیتم به بازیکن بده', hint: 'آیتم واردشده رو به بازیکن آرگومان player می‌ده.' }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let literalDraft = $state('');
  let permissionDraft = $state<CommandPermission>('gamemasters');
  let branchesDraft = $state<CommandBranch[]>([]);

  const commands = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'command' }> => n.kind === 'command')
  );
  const command = $derived.by<CommandNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'command') return sel;
    return commands[0] ?? null;
  });
  const preview = $derived(command ? app.snapshot?.commandPreview?.[command.uuid] ?? null : null);
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!command || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === command.uuid);
  });

  function cloneBranches(list: CommandBranch[]): CommandBranch[] {
    return list.map((b) => ({
      ...b,
      arguments: b.arguments.map((a) => ({ ...a, choices: [...a.choices] }))
    }));
  }

  function syncFrom(c: CommandNode | null) {
    if (!c) return;
    untrack(() => {
      nameFaDraft = c.nameFa;
      nameEnDraft = c.nameEn;
      literalDraft = c.literal;
      permissionDraft = c.permission;
      branchesDraft = cloneBranches(c.branches);
    });
  }

  $effect(() => {
    const uuid = command?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(command);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR');
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !command) return null;
    return {
      code: 'command.command',
      severity: 'error',
      nodeUuid: command.uuid,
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

  function branchIssues(bi: number): ValidationIssue[] {
    const prefix = `branches[${bi}]`;
    const out = issues.filter(
      (i) => i.field === prefix || i.field.startsWith(prefix + '.') || i.field.startsWith(prefix + '[')
    );
    const local = localIssue();
    if (
      local &&
      (local.field === prefix || local.field.startsWith(prefix + '.') || local.field.startsWith(prefix + '[')) &&
      !out.some((i) => i.messageFa === local.messageFa)
    ) {
      out.push(local);
    }
    return out;
  }

  async function setField(update: CommandFieldUpdate) {
    if (!command) return;
    await app.runCommand({ cmd: 'SetCommandField', uuid: command.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn' | 'literal', value: string) {
    if (!command) return;
    const v = field === 'literal' ? value.trim().toLowerCase() : value.trim();
    if (v !== command[field]) await setField({ field, value: v } as CommandFieldUpdate);
  }

  async function commitPermission(value: CommandPermission) {
    permissionDraft = value;
    if (command && value !== command.permission) {
      await setField({ field: 'permission', value });
    }
  }

  async function commitBranches(next: CommandBranch[]) {
    if (!command) return;
    branchesDraft = cloneBranches(next);
    await setField({ field: 'branches', value: next });
  }

  function patchBranch(bi: number, patch: Partial<CommandBranch>): CommandBranch[] {
    const next = cloneBranches(branchesDraft);
    next[bi] = { ...next[bi], ...patch };
    return next;
  }

  async function updateBranchLiteral(bi: number, raw: string) {
    const value = raw.trim().toLowerCase();
    if (branchesDraft[bi].literal === value) return;
    await commitBranches(patchBranch(bi, { literal: value }));
  }

  async function updateBranchAction(bi: number, value: CommandActionKind) {
    if (branchesDraft[bi].action === value) return;
    await commitBranches(patchBranch(bi, { action: value }));
  }

  async function updateBranchText(bi: number, raw: string) {
    if (branchesDraft[bi].text === raw) return;
    await commitBranches(patchBranch(bi, { text: raw }));
  }

  function patchArg(bi: number, ai: number, patch: Partial<CommandArgument>): CommandBranch[] {
    const next = cloneBranches(branchesDraft);
    next[bi].arguments[ai] = { ...next[bi].arguments[ai], ...patch };
    return next;
  }

  async function updateArgName(bi: number, ai: number, raw: string) {
    const value = raw.trim();
    if (branchesDraft[bi].arguments[ai].name === value) return;
    await commitBranches(patchArg(bi, ai, { name: value }));
  }

  async function updateArgKind(bi: number, ai: number, value: CommandArgKind) {
    if (branchesDraft[bi].arguments[ai].kind === value) return;
    await commitBranches(patchArg(bi, ai, { kind: value }));
  }

  async function updateArgNumber(bi: number, ai: number, key: 'min' | 'max', raw: string) {
    const parsed = Math.round(Number(raw));
    if (!Number.isFinite(parsed) || branchesDraft[bi].arguments[ai][key] === parsed) return;
    await commitBranches(patchArg(bi, ai, { [key]: parsed } as Partial<CommandArgument>));
  }

  async function updateArgChoices(bi: number, ai: number, raw: string) {
    const choices = raw
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean);
    const prev = branchesDraft[bi].arguments[ai].choices;
    if (prev.length === choices.length && prev.every((v, i) => v === choices[i])) return;
    await commitBranches(patchArg(bi, ai, { choices }));
  }

  async function addBranch() {
    const used = new Set(branchesDraft.map((b) => b.literal));
    let n = branchesDraft.length + 1;
    let literal = `branch${n}`;
    while (used.has(literal)) {
      n += 1;
      literal = `branch${n}`;
    }
    await commitBranches([
      ...cloneBranches(branchesDraft),
      { literal, arguments: [], action: 'message', text: 'سلام' }
    ]);
  }

  async function removeBranch(bi: number) {
    await commitBranches(branchesDraft.filter((_, i) => i !== bi));
  }

  async function addArg(bi: number) {
    const branch = branchesDraft[bi];
    const used = new Set(branch.arguments.map((a) => a.name));
    let n = branch.arguments.length + 1;
    let name = `arg${n}`;
    while (used.has(name)) {
      n += 1;
      name = `arg${n}`;
    }
    const next = cloneBranches(branchesDraft);
    next[bi].arguments = [
      ...next[bi].arguments,
      { name, kind: 'integer', min: 1, max: 100, choices: [] }
    ];
    await commitBranches(next);
  }

  async function removeArg(bi: number, ai: number) {
    const next = cloneBranches(branchesDraft);
    next[bi].arguments = next[bi].arguments.filter((_, i) => i !== ai);
    await commitBranches(next);
  }

  async function createCommand() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:command`;
    const outcome = await app.runCommand({
      cmd: 'CreateCommand',
      id,
      nameFa: newFa.trim() || 'دستور تازه',
      nameEn: newEn.trim() || 'New Command',
      literal: null
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن دستور نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'commands');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeCommand() {
    if (!command) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: command.uuid });
    if (outcome) {
      app.notify('info', 'دستور حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = commands.find((c) => c.uuid !== command.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  function actionHint(action: CommandActionKind): string {
    return ACTIONS.find((a) => a.id === action)?.hint ?? '';
  }

  function kindLabel(kind: CommandArgKind): string {
    return KINDS.find((k) => k.id === kind)?.label ?? kind;
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
  const branchCount = $derived(branchesDraft.length);
  const argCount = $derived(branchesDraft.reduce((sum, b) => sum + b.arguments.length, 0));
</script>

{#if !command}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="command" size={38} /></div>
      <h3>هنوز دستوری نساختی</h3>
      <p>
        دستور Brigadier با شاخه‌ها، آرگومان‌های عدد و متن و بازیکن و آیتم، سطح دسترسی امن و پیام‌های فارسی بساز.
        خطاهای عدد و آرگومان به‌جای پیام انگلیسی با توضیح فارسی نشون داده می‌شن.
      </p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-command">
        <Icon name="plus" size={14} /> دستور تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="command-create-card">
          <div class="two-col">
            <div class="field">
              <label for="new-command-fa">اسم فارسی</label>
              <input id="new-command-fa" class="input" bind:value={newFa} data-testid="new-command-fa" placeholder="دستور اخگر" />
            </div>
            <div class="field">
              <label for="new-command-en">اسم انگلیسی</label>
              <input id="new-command-en" class="input ltr" bind:value={newEn} data-testid="new-command-en" placeholder="Ember Command" />
            </div>
          </div>
          <div class="field">
            <label for="new-command-id">شناسه</label>
            <input id="new-command-id" class="input ltr mono" bind:value={newId} data-testid="new-command-id" placeholder="firecraft:ember_cmd" />
          </div>
          {#if createError}
            <div class="field-error" data-testid="command-create-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createCommand} disabled={app.busy} data-testid="create-command-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="command-panel" data-testid="command-section">
    <header class="command-head">
      <div class="row">
        <span class="c-ico"><Icon name="command" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ دستور {command.nameFa || command.nameEn}</h3>
          <div class="ltr mono faint tiny">{command.id}</div>
        </div>
        <button class="btn small" onclick={() => (creating = !creating)} data-testid="command-new">
          <Icon name="plus" size={13} /> دستور تازه
        </button>
        <button class="icon-btn danger" onclick={removeCommand} aria-label="حذف دستور" data-testid="command-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="command-pills">
        <span class="pill accent ltr mono">/{literalDraft}</span>
        <span class="pill">{PERMISSIONS.find((p) => p.id === permissionDraft)?.label}</span>
        <span class="pill">{fa(branchCount)} شاخه</span>
        <span class="pill">{fa(argCount)} آرگومان</span>
      </div>
    </header>

    {#if creating}
      <div class="create-card" data-testid="command-create-card">
        <div class="two-col">
          <div class="field">
            <label for="new-command-fa">اسم فارسی</label>
            <input id="new-command-fa" class="input" bind:value={newFa} data-testid="new-command-fa" />
          </div>
          <div class="field">
            <label for="new-command-en">اسم انگلیسی</label>
            <input id="new-command-en" class="input ltr" bind:value={newEn} data-testid="new-command-en" />
          </div>
        </div>
        <div class="field">
          <label for="new-command-id">شناسه</label>
          <input id="new-command-id" class="input ltr mono" bind:value={newId} data-testid="new-command-id" />
        </div>
        {#if createError}
          <div class="field-error" data-testid="command-create-error"><Icon name="warning" size={12} /> {createError}</div>
        {/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createCommand} disabled={app.busy} data-testid="create-command-submit">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}

    {#if localIssue()}
      <div class="field-error" data-testid="command-command-error"><Icon name="warning" size={12} /> {localIssue()?.messageFa}</div>
    {/if}

    <section class="card" data-testid="command-completion-section">
      <div class="section-title">پیش‌نمایش تکمیل خودکار (Tab)</div>
      <div class="completion-root">
        <code class="ltr mono root-line">/{preview?.literal ?? literalDraft} </code>
        <div class="chip-row">
          {#each preview?.rootCompletions ?? [] as completion (completion)}
            <span class="path-chip ltr mono" data-testid="command-root-chip">{completion}</span>
          {/each}
        </div>
      </div>
      <div class="path-list" data-testid="command-paths">
        {#each preview?.paths ?? [] as path (path.path)}
          <div class="path-row" data-testid="command-path">
            <code class="ltr mono path-code">{path.path}</code>
            <span class="path-action" data-testid="command-path-action">{path.actionLabelFa}</span>
            {#if path.text}
              <span class="path-text">{path.text}</span>
            {/if}
            {#if path.choices.length > 0}
              <div class="chip-row">
                {#each path.choices as choice (choice)}
                  <span class="choice-chip ltr mono">{choice}</span>
                {/each}
              </div>
            {/if}
          </div>
        {/each}
      </div>
      <div class="note" data-testid="command-limits">
        <Icon name="info" size={13} />
        <ul>
          {#each preview?.limitsFa ?? [] as limit (limit)}
            <li>{limit}</li>
          {/each}
        </ul>
      </div>
    </section>

    <section class="card" data-testid="command-title-section">
      <div class="section-title">عنوان و کلمهٔ دستور</div>
      <div class="two-col">
        <div class="field">
          <label for="command-name-fa">اسم فارسی</label>
          <input
            id="command-name-fa"
            class="input"
            bind:value={nameFaDraft}
            onchange={() => commitText('nameFa', nameFaDraft)}
            data-testid="command-name-fa"
          />
          {#each issuesFor('nameFa') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="command-name-en">اسم انگلیسی</label>
          <input
            id="command-name-en"
            class="input ltr"
            bind:value={nameEnDraft}
            onchange={() => commitText('nameEn', nameEnDraft)}
            data-testid="command-name-en"
          />
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="command-literal">کلمهٔ دستور (بدون /)</label>
          <div class="literal-row">
            <span class="slash ltr">/</span>
            <input
              id="command-literal"
              class="input ltr mono"
              bind:value={literalDraft}
              onchange={() => commitText('literal', literalDraft)}
              data-testid="command-literal"
            />
          </div>
          <span class="hint">این کلمه اول دستور می‌آد؛ مثلاً /{literalDraft} greet. با دستورهای خود بازی قاطی نشه.</span>
          {#each issuesFor('literal') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="command-literal-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="command-permission">سطح دسترسی</label>
          <select
            id="command-permission"
            class="select"
            value={permissionDraft}
            onchange={(e) => commitPermission((e.currentTarget as HTMLSelectElement).value as CommandPermission)}
            data-testid="command-permission"
          >
            {#each PERMISSIONS as p (p.id)}
              <option value={p.id}>{p.label}</option>
            {/each}
          </select>
          <span class="hint">{PERMISSIONS.find((p) => p.id === permissionDraft)?.hint}</span>
          {#each issuesFor('permission') as e (e.code + e.messageFa)}
            <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="command-permission-issue">
              <Icon name="warning" size={12} /> {e.messageFa}
            </div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="command-branches-section">
      <div class="section-row">
        <div>
          <div class="section-title">شاخه‌ها و دستورها</div>
          <span class="hint">هر شاخه یه زیردستور مثل /{literalDraft} greet با آرگومان‌ها و کاری که انجام می‌ده.</span>
        </div>
        <button class="btn small" onclick={addBranch} data-testid="command-branch-add">
          <Icon name="plus" size={12} /> شاخه
        </button>
      </div>
      {#each issues.filter((i) => i.field === 'branches' || i.field.startsWith('branches[')) as e (e.code + e.field + e.messageFa)}
        {#if !e.field.startsWith('branches[')}
          <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="command-branch-issue">
            <Icon name="warning" size={12} /> {e.messageFa}
          </div>
        {/if}
      {/each}
      {#if branchesDraft.length === 0}
        <div class="note" data-testid="command-branch-empty">
          <Icon name="info" size={13} /> هنوز شاخه‌ای نداری؛ دستور فقط با /{literalDraft} ثبت می‌شه و کاری انجام نمی‌ده.
        </div>
      {/if}
      {#each branchesDraft as branch, bi (bi)}
        <div class="branch-card" data-testid="command-branch-row">
          <div class="branch-head">
            <span class="rule-num">{fa(bi + 1)}</span>
            <div class="grow two-col">
              <div class="field">
                <label>کلمهٔ شاخه</label>
                <input
                  class="input ltr mono"
                  value={branch.literal}
                  onchange={(e) => updateBranchLiteral(bi, (e.currentTarget as HTMLInputElement).value)}
                  data-testid={`command-branch-${bi}-literal`}
                />
              </div>
              <div class="field">
                <label>کاری که انجام می‌ده</label>
                <select
                  class="select"
                  value={branch.action}
                  onchange={(e) => updateBranchAction(bi, (e.currentTarget as HTMLSelectElement).value as CommandActionKind)}
                  data-testid={`command-branch-${bi}-action`}
                >
                  {#each ACTIONS as a (a.id)}
                    <option value={a.id}>{a.label}</option>
                  {/each}
                </select>
              </div>
            </div>
            <button class="icon-btn danger small-ico" onclick={() => removeBranch(bi)} aria-label="حذف شاخه" data-testid={`command-branch-remove-${bi}`}>
              <Icon name="trash" size={12} />
            </button>
          </div>
          <div class="branch-hint">
            <Icon name="info" size={12} /> {actionHint(branch.action)}
          </div>
          {#if branch.action === 'message' || branch.action === 'give_item'}
            <div class="field">
              <label>{branch.action === 'message' ? 'متن پیام (از {اسم‌آرگومان} استفاده کن)' : 'شناسهٔ آیتمی که داده می‌شه'}</label>
              <input
                class={branch.action === 'message' ? 'input' : 'input ltr mono'}
                value={branch.text}
                onchange={(e) => updateBranchText(bi, (e.currentTarget as HTMLInputElement).value)}
                data-testid={`command-branch-${bi}-text`}
              />
            </div>
          {/if}
          <div class="args-head">
            <span class="args-title">آرگومان‌ها</span>
            <button class="btn small" onclick={() => addArg(bi)} data-testid={`command-branch-${bi}-arg-add`}>
              <Icon name="plus" size={11} /> آرگومان
            </button>
          </div>
          {#if branch.arguments.length === 0}
            <div class="hint">این شاخه آرگومان نداره.</div>
          {/if}
          {#each branch.arguments as arg, ai (ai)}
            <div class="arg-row" data-testid={`command-arg-row-${bi}-${ai}`}>
              <div class="arg-fields">
                <label class="mini-field">
                  <span>اسم</span>
                  <input
                    class="input ltr mono"
                    value={arg.name}
                    onchange={(e) => updateArgName(bi, ai, (e.currentTarget as HTMLInputElement).value)}
                    data-testid={`command-branch-${bi}-arg-${ai}-name`}
                  />
                </label>
                <label class="mini-field">
                  <span>نوع</span>
                  <select
                    class="select"
                    value={arg.kind}
                    onchange={(e) => updateArgKind(bi, ai, (e.currentTarget as HTMLSelectElement).value as CommandArgKind)}
                    data-testid={`command-branch-${bi}-arg-${ai}-kind`}
                  >
                    {#each KINDS as k (k.id)}
                      <option value={k.id}>{k.label}</option>
                    {/each}
                  </select>
                </label>
                {#if arg.kind === 'integer'}
                  <label class="mini-field narrow">
                    <span>کمترین</span>
                    <input
                      class="input"
                      type="number"
                      value={arg.min}
                      onchange={(e) => updateArgNumber(bi, ai, 'min', (e.currentTarget as HTMLInputElement).value)}
                      data-testid={`command-branch-${bi}-arg-${ai}-min`}
                    />
                  </label>
                  <label class="mini-field narrow">
                    <span>بیشترین</span>
                    <input
                      class="input"
                      type="number"
                      value={arg.max}
                      onchange={(e) => updateArgNumber(bi, ai, 'max', (e.currentTarget as HTMLInputElement).value)}
                      data-testid={`command-branch-${bi}-arg-${ai}-max`}
                    />
                  </label>
                {/if}
                {#if arg.kind === 'string'}
                  <label class="mini-field wide">
                    <span>پیشنهادها (با ویرگول)</span>
                    <input
                      class="input ltr mono"
                      value={arg.choices.join(', ')}
                      onchange={(e) => updateArgChoices(bi, ai, (e.currentTarget as HTMLInputElement).value)}
                      data-testid={`command-branch-${bi}-arg-${ai}-choices`}
                    />
                  </label>
                {/if}
              </div>
              <button class="icon-btn danger small-ico" onclick={() => removeArg(bi, ai)} aria-label="حذف آرگومان" data-testid={`command-branch-${bi}-arg-remove-${ai}`}>
                <Icon name="trash" size={12} />
              </button>
            </div>
          {/each}
          <div class="path-summary">
            <Icon name="command" size={12} />
            <code class="ltr mono">/{literalDraft} {branch.literal}{#each branch.arguments as arg} &lt;{arg.name}:{kindLabel(arg.kind)}&gt;{/each}</code>
          </div>
          {#each branchIssues(bi) as e (e.code + e.field + e.messageFa)}
            <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="command-branch-issue">
              <Icon name="warning" size={12} /> {e.messageFa}
            </div>
          {/each}
        </div>
      {/each}
    </section>

    <section class="card sync-card" data-testid="command-sync-note">
      <div class="section-title">دستور سمت سرور، پیشنهاد سمت بازیکن</div>
      <p>
        <strong>سرور</strong> درخت Brigadier رو ثبت می‌کنه، سطح دسترسی رو چک می‌کنه و کار شاخه رو انجام می‌ده.
        <strong>بازیکن</strong> پیشنهادهای تکمیل (اسم شاخه‌ها و پیشنهادهای متنی) رو با <span class="ltr">SuggestLiteralString</span>
        می‌بینه. پیام‌های خطای عدد و آرگومان از <span class="ltr">BlockiaCommandSupport</span> به فارسی می‌آد.
      </p>
    </section>

    <section class="card" data-testid="command-export-section">
      <div class="section-title">فایل‌های خروجی این دستور</div>
      <div class="file-list">
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/registry/ModCommands.java</code>
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/command/BlockiaCommandSupport.java</code>
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/{modId.charAt(0).toUpperCase() + modId.slice(1)}Mod.java</code>
      </div>
    </section>
  </div>
{/if}

<style>
  .command-panel {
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
  .command-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(196, 160, 255, 0.34);
    background: linear-gradient(180deg, rgba(196, 160, 255, 0.13), rgba(196, 160, 255, 0.02));
  }
  .command-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .c-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    background: rgba(196, 160, 255, 0.16);
    border: 1px solid rgba(196, 160, 255, 0.42);
    flex: 0 0 auto;
  }
  .command-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .command-panel .pill {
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
  .completion-root {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border-radius: 10px;
    border: 1px solid rgba(196, 160, 255, 0.28);
    background: rgba(196, 160, 255, 0.06);
  }
  .root-line {
    font-size: 12px;
    color: #eadfff;
    font-weight: 700;
  }
  .chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .path-chip,
  .choice-chip {
    padding: 2px 7px;
    border-radius: 999px;
    border: 1px solid rgba(196, 160, 255, 0.35);
    background: rgba(20, 14, 32, 0.72);
    color: #efe6ff;
    font-size: 10px;
  }
  .choice-chip {
    border-color: rgba(255, 211, 138, 0.4);
    color: #ffe0b5;
  }
  .path-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .path-row {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.4);
  }
  .path-code {
    font-size: 10px;
    color: #e8eef8;
    overflow-wrap: anywhere;
  }
  .path-action {
    font-size: 9.5px;
    color: #cdb7f5;
  }
  .path-text {
    font-size: 9.5px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .note {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding: 7px 8px;
    border-radius: 9px;
    border: 1px solid rgba(196, 160, 255, 0.25);
    background: rgba(196, 160, 255, 0.06);
    color: #eadfff;
    font-size: 10.5px;
    line-height: 1.7;
  }
  .note ul {
    margin: 0;
    padding: 0 0 0 15px;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .literal-row {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .slash {
    font-size: 15px;
    font-weight: 700;
    color: #eadfff;
  }
  .branch-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(8, 5, 16, 0.42);
  }
  .branch-head {
    display: flex;
    align-items: flex-start;
    gap: 6px;
  }
  .branch-hint {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    font-size: 9.5px;
    color: var(--muted);
    line-height: 1.6;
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
    background: #d9c2ff;
    flex: 0 0 auto;
    margin-top: 18px;
  }
  .args-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }
  .args-title {
    font-size: 10.5px;
    font-weight: 700;
    color: #e8eef8;
  }
  .arg-row {
    display: flex;
    align-items: flex-end;
    gap: 6px;
    padding: 5px 6px;
    border-radius: 8px;
    border: 1px dashed var(--border);
    background: rgba(255, 255, 255, 0.015);
  }
  .arg-fields {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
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
    flex: 1 1 88px;
  }
  .mini-field.narrow {
    flex: 0 1 64px;
  }
  .mini-field.wide {
    flex: 1 1 130px;
  }
  .mini-field span {
    white-space: nowrap;
  }
  .mini-field .input,
  .mini-field .select {
    padding: 3px 5px;
    font-size: 10.5px;
    min-width: 0;
    width: 100%;
  }
  .small-ico {
    width: 24px;
    height: 24px;
    flex: 0 0 auto;
  }
  .path-summary {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 9.5px;
    color: #cdb7f5;
    overflow-wrap: anywhere;
  }
  .sync-card p {
    margin: 0;
    font-size: 11px;
    line-height: 1.9;
    color: var(--muted);
  }
  .sync-card strong {
    color: #eadfff;
  }
  .field-warning {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    color: #ffd38a;
    font-size: 11px;
    line-height: 1.6;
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
  }
</style>
