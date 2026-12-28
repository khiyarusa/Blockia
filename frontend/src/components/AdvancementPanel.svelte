<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    AdvancementFieldUpdate,
    AdvancementFrame,
    AdvancementNode,
    AdvancementTriggerKind,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const TRIGGERS: { id: AdvancementTriggerKind; label: string; hint: string; targetLabel: string }[] = [
    {
      id: 'obtain_item',
      label: 'آیتم رو به دست بیار',
      hint: 'وقتی بازیکن این آیتم رو بگیره، دستاورد باز می‌شه.',
      targetLabel: 'آیتم شرط'
    },
    {
      id: 'kill_mob',
      label: 'موجود رو شکست بده',
      hint: 'وقتی بازیکن این موجود رو بکشه، دستاورد باز می‌شه.',
      targetLabel: 'موجود شرط'
    },
    {
      id: 'enter_biome',
      label: 'وارد زیست‌بوم بشو',
      hint: 'وقتی بازیکن وارد این زیست‌بوم بشه، دستاورد باز می‌شه.',
      targetLabel: 'زیست‌بوم شرط'
    },
    {
      id: 'craft_recipe',
      label: 'دستور ساخت باز بشه',
      hint: 'وقتی این دستور ساخت برای بازیکن باز بشه، دستاورد ثبت می‌شه.',
      targetLabel: 'دستور ساخت شرط'
    }
  ];
  const FRAMES: { id: AdvancementFrame; label: string; hint: string }[] = [
    { id: 'task', label: 'کار معمولی', hint: 'کادر گرد معمولی؛ برای کارهای روزمره.' },
    { id: 'goal', label: 'هدف', hint: 'کادر گردگوشه؛ برای هدف‌های بزرگ‌تر.' },
    { id: 'challenge', label: 'چالش', hint: 'کادر تیز و متفاوت؛ برای کارهای سخت.' }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let descFaDraft = $state('');
  let descEnDraft = $state('');
  let iconDraft = $state('');
  let frameDraft = $state<AdvancementFrame>('task');
  let parentDraft = $state('');
  let triggerKindDraft = $state<AdvancementTriggerKind>('obtain_item');
  let triggerTargetDraft = $state('');
  let rewardXpDraft = $state(0);
  let rewardRecipesDraft = $state<string[]>([]);

  const advancements = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'advancement' }> => n.kind === 'advancement')
  );
  const advancement = $derived.by<AdvancementNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'advancement') return sel;
    return advancements[0] ?? null;
  });
  const preview = $derived(advancement ? app.snapshot?.advancementPreview?.[advancement.uuid] ?? null : null);
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!advancement || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === advancement.uuid);
  });

  const itemOptions = $derived.by(() => {
    const ids: string[] = [];
    for (const n of app.sortedNodes()) {
      if (n.kind === 'item' || n.kind === 'block' || n.kind === 'machine') ids.push(n.id);
    }
    ids.sort();
    return [...new Set(ids)];
  });
  const triggerOptions = $derived.by(() => {
    if (!app.snapshot) return [];
    const nodes = Object.values(app.snapshot.project.nodes);
    if (triggerKindDraft === 'obtain_item') return itemOptions;
    if (triggerKindDraft === 'kill_mob') {
      return nodes.filter((n) => n.kind === 'mob').map((n) => n.id).sort();
    }
    if (triggerKindDraft === 'enter_biome') {
      return nodes.filter((n) => n.kind === 'biome').map((n) => n.id).sort();
    }
    return nodes.filter((n) => n.kind === 'recipe').map((n) => n.id).sort();
  });
  const recipeOptions = $derived.by(() => {
    if (!app.snapshot) return [];
    return Object.values(app.snapshot.project.nodes)
      .filter((n) => n.kind === 'recipe')
      .map((n) => n.id)
      .sort();
  });
  const parentOptions = $derived(advancements.filter((a) => a.uuid !== advancement?.uuid));
  const triggerMeta = $derived(TRIGGERS.find((t) => t.id === triggerKindDraft) ?? TRIGGERS[0]);
  const frameMeta = $derived(FRAMES.find((f) => f.id === frameDraft) ?? FRAMES[0]);

  const treeRows = $derived.by(() => {
    const list = advancements;
    const byId = new Map(list.map((a) => [a.id, a]));
    const depthOf = (a: AdvancementNode): number => {
      let depth = 0;
      const seen = new Set<string>([a.id]);
      let parent = a.parent;
      while (parent && byId.has(parent) && !seen.has(parent)) {
        seen.add(parent);
        depth += 1;
        parent = byId.get(parent)?.parent ?? null;
      }
      return depth;
    };
    return list
      .map((a) => ({ node: a, depth: depthOf(a) }))
      .sort((x, y) => x.depth - y.depth || x.node.id.localeCompare(y.node.id));
  });

  function syncFrom(a: AdvancementNode | null) {
    if (!a) return;
    untrack(() => {
      nameFaDraft = a.nameFa;
      nameEnDraft = a.nameEn;
      descFaDraft = a.descriptionFa;
      descEnDraft = a.descriptionEn;
      iconDraft = a.icon;
      frameDraft = a.frame;
      parentDraft = a.parent ?? '';
      triggerKindDraft = a.triggerKind;
      triggerTargetDraft = a.triggerTarget;
      rewardXpDraft = a.rewardXp;
      rewardRecipesDraft = [...a.rewardRecipes];
    });
  }

  $effect(() => {
    const uuid = advancement?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(advancement);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR');
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !advancement) return null;
    return {
      code: 'advancement.command',
      severity: 'error',
      nodeUuid: advancement.uuid,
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

  async function setField(update: AdvancementFieldUpdate) {
    if (!advancement) return;
    const outcome = await app.runCommand({ cmd: 'SetAdvancementField', uuid: advancement.uuid, update });
    if (!outcome) syncFrom(advancement);
    return outcome;
  }

  async function commitText(
    field: 'nameFa' | 'nameEn' | 'descriptionFa' | 'descriptionEn',
    value: string
  ) {
    if (!advancement) return;
    const v = value.trim();
    if (v !== advancement[field]) await setField({ field, value: v } as AdvancementFieldUpdate);
  }

  async function commitChoice(field: 'icon' | 'triggerKind' | 'triggerTarget', value: string) {
    if (!advancement) return;
    const current = advancement[field];
    if (value === current) return;
    await setField({ field, value } as AdvancementFieldUpdate);
  }

  async function commitFrame(value: AdvancementFrame) {
    frameDraft = value;
    if (advancement && value !== advancement.frame) await setField({ field: 'frame', value });
  }

  async function commitParent(value: string) {
    parentDraft = value;
    const current = advancement?.parent ?? '';
    if (advancement && value !== current) {
      await setField({ field: 'parent', value: value.trim() ? value.trim() : null });
    }
  }

  async function commitXp(raw: string) {
    const parsed = Math.round(Number(raw));
    if (!Number.isFinite(parsed) || parsed < 0) return;
    if (advancement && parsed !== advancement.rewardXp) {
      await setField({ field: 'rewardXp', value: parsed });
    }
  }

  async function toggleRecipe(recipeId: string) {
    if (!advancement) return;
    const set = new Set(rewardRecipesDraft);
    if (set.has(recipeId)) set.delete(recipeId);
    else set.add(recipeId);
    const next = recipeOptions.filter((r) => set.has(r));
    rewardRecipesDraft = next;
    await setField({ field: 'rewardRecipes', value: next });
  }

  async function createAdvancement() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:advancement`;
    const outcome = await app.runCommand({
      cmd: 'CreateAdvancement',
      id,
      nameFa: newFa.trim() || 'دستاورد تازه',
      nameEn: newEn.trim() || 'New Advancement',
      icon: null
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن دستاورد نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'advancements');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeAdvancement() {
    if (!advancement) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: advancement.uuid });
    if (outcome) {
      app.notify('info', 'دستاورد حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = advancements.find((a) => a.uuid !== advancement.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
  const advPath = $derived((advancement?.id ?? 'advancement').split(':').slice(1).join('/') || 'advancement');
</script>

{#if !advancement}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="advancement" size={38} /></div>
      <h3>هنوز دستاوردی نساختی</h3>
      <p>
        دستاورد بساز تا بازیکن با گرفتن آیتم، کشتن موجود، ورود به زیست‌بوم یا باز کردن دستور ساخت یه هدف تازه بگیره.
        جایزه، والد و آیکون رو هم می‌تونی تنظیم کنی.
      </p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-advancement">
        <Icon name="plus" size={14} /> دستاورد تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="advancement-create-card">
          <div class="two-col">
            <div class="field">
              <label for="new-advancement-fa">اسم فارسی</label>
              <input id="new-advancement-fa" class="input" bind:value={newFa} data-testid="new-advancement-fa" placeholder="اولین اخگر" />
            </div>
            <div class="field">
              <label for="new-advancement-en">اسم انگلیسی</label>
              <input id="new-advancement-en" class="input ltr" bind:value={newEn} data-testid="new-advancement-en" placeholder="First Ember" />
            </div>
          </div>
          <div class="field">
            <label for="new-advancement-id">شناسه</label>
            <input id="new-advancement-id" class="input ltr mono" bind:value={newId} data-testid="new-advancement-id" placeholder="firecraft:ember_root" />
          </div>
          {#if createError}
            <div class="field-error" data-testid="advancement-create-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createAdvancement} disabled={app.busy} data-testid="create-advancement-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="advancement-panel" data-testid="advancement-section">
    <header class="adv-head">
      <div class="row">
        <span class="a-ico"><Icon name="advancement" size={15} /></span>
        <div class="grow">
          <h3>دستاورد {advancement.nameFa || advancement.nameEn}</h3>
          <div class="ltr mono faint tiny">{advancement.id}</div>
        </div>
        <button class="btn small" onclick={() => (creating = !creating)} data-testid="advancement-new">
          <Icon name="plus" size={13} /> دستاورد تازه
        </button>
        <button class="icon-btn danger" onclick={removeAdvancement} aria-label="حذف دستاورد" data-testid="advancement-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="adv-pills">
        <span class="pill accent">{preview?.triggerLabelFa ?? triggerMeta.label}</span>
        <span class="pill">{preview?.frameLabelFa ?? frameMeta.label}</span>
        <span class="pill">{fa(rewardXpDraft)} تجربه</span>
        <span class="pill">{advancement.parent ? 'فرزند درخت' : 'ریشه'}</span>
      </div>
    </header>

    {#if creating}
      <div class="create-card" data-testid="advancement-create-card">
        <div class="two-col">
          <div class="field">
            <label for="new-advancement-fa">اسم فارسی</label>
            <input id="new-advancement-fa" class="input" bind:value={newFa} data-testid="new-advancement-fa" />
          </div>
          <div class="field">
            <label for="new-advancement-en">اسم انگلیسی</label>
            <input id="new-advancement-en" class="input ltr" bind:value={newEn} data-testid="new-advancement-en" />
          </div>
        </div>
        <div class="field">
          <label for="new-advancement-id">شناسه</label>
          <input id="new-advancement-id" class="input ltr mono" bind:value={newId} data-testid="new-advancement-id" />
        </div>
        {#if createError}
          <div class="field-error" data-testid="advancement-create-error"><Icon name="warning" size={12} /> {createError}</div>
        {/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createAdvancement} disabled={app.busy} data-testid="create-advancement-submit">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}

    {#if localIssue()}
      <div class="field-error" data-testid="advancement-command-error"><Icon name="warning" size={12} /> {localIssue()?.messageFa}</div>
    {/if}

    <section class="card" data-testid="advancement-tree-section">
      <div class="section-title">درخت دستاوردها</div>
      <span class="hint">هر دستاورد می‌تونه زیر یه دستاورد والد بیاد؛ حلقه توی زنجیرهٔ والد قبول نمی‌شه.</span>
      <div class="tree-list">
        {#each treeRows as row (row.node.uuid)}
          <button
            class="tree-row"
            class:active={row.node.uuid === advancement.uuid}
            style={`--depth:${row.depth}`}
            data-testid="advancement-tree-row"
            data-id={row.node.id}
            data-depth={row.depth}
            onclick={() => app.select(row.node.uuid, 'advancements')}
          >
            {#if row.depth > 0}<span class="tree-branch">↳</span>{/if}
            <span class="tree-ico"><Icon name="advancement" size={12} /></span>
            <span class="tree-name">{row.node.nameFa || row.node.nameEn || row.node.id}</span>
            <span class="tree-id ltr mono faint tiny">{row.node.id}</span>
          </button>
        {/each}
      </div>
    </section>

    <section class="card preview-card" data-testid="advancement-preview-section">
      <div class="preview-top">
        <div class="trophy-tile"><Icon name="advancement" size={30} /></div>
        <div class="grow">
          <div class="pv-title">{nameFaDraft || nameEnDraft || advancement.id}</div>
          <div class="pv-desc">{descFaDraft || descEnDraft || 'بدون توضیح'}</div>
          <div class="pv-keys ltr mono faint tiny">{preview?.titleKey}</div>
        </div>
        <span class={`frame-badge frame-${frameDraft}`}>{preview?.frameLabelFa ?? frameMeta.label}</span>
      </div>
      <div class="pv-rows">
        <div><span class="pv-k">شرط:</span> {preview?.triggerLabelFa}</div>
        <div><span class="pv-k">والد:</span> {preview?.parentLabelFa}</div>
        <div><span class="pv-k">آیکون:</span> <span class="ltr mono">{advancement.icon}</span></div>
        <div><span class="pv-k">جایزه:</span> {preview?.rewardsLabelFa}</div>
        <div><span class="pv-k">عمق درخت:</span> {fa(preview?.treeDepth ?? 0)}</div>
      </div>
      <details class="json-details" open>
        <summary>پیش‌نمایش JSON دستاورد (همون فایلی که توی jar می‌ره)</summary>
        <pre class="json-preview ltr mono" data-testid="advancement-json-preview">{preview?.jsonPreview}</pre>
      </details>
    </section>

    <section class="card" data-testid="advancement-trigger-section">
      <div class="section-title">شرط باز شدن دستاورد</div>
      <div class="two-col">
        <div class="field">
          <label for="advancement-trigger-kind">کِی باز بشه؟</label>
          <select
            id="advancement-trigger-kind"
            class="select"
            value={triggerKindDraft}
            onchange={(e) => commitChoice('triggerKind', (e.currentTarget as HTMLSelectElement).value)}
            data-testid="advancement-trigger-kind"
          >
            {#each TRIGGERS as t (t.id)}<option value={t.id}>{t.label}</option>{/each}
          </select>
          <span class="hint">{triggerMeta.hint}</span>
        </div>
        <div class="field">
          <label for="advancement-trigger-target">{triggerMeta.targetLabel}</label>
          <select
            id="advancement-trigger-target"
            class="select ltr mono"
            value={triggerTargetDraft}
            onchange={(e) => commitChoice('triggerTarget', (e.currentTarget as HTMLSelectElement).value)}
            data-testid="advancement-trigger-target"
          >
            {#if triggerTargetDraft && !triggerOptions.includes(triggerTargetDraft)}
              <option value={triggerTargetDraft}>{triggerTargetDraft} (نامعتبر)</option>
            {/if}
            {#each triggerOptions as opt (opt)}<option value={opt}>{opt}</option>{/each}
          </select>
          {#if triggerOptions.length === 0}
            <span class="hint warn-hint">هنوز چیزی برای این شرط توی پروژه نساختی؛ اول از بخش‌های دیگه بسازش.</span>
          {/if}
          {#each issuesFor('triggerTarget') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="advancement-trigger-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="advancement-display-section">
      <div class="section-title">عنوان، توضیح و آیکون</div>
      <div class="two-col">
        <div class="field">
          <label for="advancement-name-fa">اسم فارسی</label>
          <input
            id="advancement-name-fa"
            class="input"
            bind:value={nameFaDraft}
            onchange={() => commitText('nameFa', nameFaDraft)}
            data-testid="advancement-name-fa"
          />
        </div>
        <div class="field">
          <label for="advancement-name-en">اسم انگلیسی</label>
          <input
            id="advancement-name-en"
            class="input ltr"
            bind:value={nameEnDraft}
            onchange={() => commitText('nameEn', nameEnDraft)}
            data-testid="advancement-name-en"
          />
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="advancement-description-fa">توضیح فارسی</label>
          <input
            id="advancement-description-fa"
            class="input"
            bind:value={descFaDraft}
            onchange={() => commitText('descriptionFa', descFaDraft)}
            data-testid="advancement-description-fa"
          />
        </div>
        <div class="field">
          <label for="advancement-description-en">توضیح انگلیسی</label>
          <input
            id="advancement-description-en"
            class="input ltr"
            bind:value={descEnDraft}
            onchange={() => commitText('descriptionEn', descEnDraft)}
            data-testid="advancement-description-en"
          />
        </div>
      </div>
      <div class="field">
        <label for="advancement-icon">آیکون (باید یه آیتم یا بلوک واقعی پروژه باشه)</label>
        <select
          id="advancement-icon"
          class="select ltr mono"
          value={iconDraft}
          onchange={(e) => commitChoice('icon', (e.currentTarget as HTMLSelectElement).value)}
          data-testid="advancement-icon"
        >
          {#if iconDraft && !itemOptions.includes(iconDraft)}
            <option value={iconDraft}>{iconDraft} (نامعتبر)</option>
          {/if}
          {#each itemOptions as opt (opt)}<option value={opt}>{opt}</option>{/each}
        </select>
        {#each issuesFor('icon') as e (e.code + e.messageFa)}
          <div class="field-error" data-testid="advancement-icon-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
        {/each}
        {#each issuesFor('nameFa') as e (e.code + e.messageFa)}
          <div class="field-error" data-testid="advancement-name-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="advancement-tree-reward-section">
      <div class="section-title">والد، نوع و جایزه</div>
      <div class="two-col">
        <div class="field">
          <label for="advancement-parent">دستاورد والد</label>
          <select
            id="advancement-parent"
            class="select"
            value={parentDraft}
            onchange={(e) => commitParent((e.currentTarget as HTMLSelectElement).value)}
            data-testid="advancement-parent"
          >
            <option value="">بدون والد (ریشه)</option>
            {#each parentOptions as p (p.uuid)}<option value={p.id}>{p.nameFa || p.id}</option>{/each}
          </select>
          <span class="hint">اگه والد داشته باشه، توی درخت زیر همون دستاورد نشون داده می‌شه.</span>
          {#each issuesFor('parent') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="advancement-parent-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="advancement-frame">نوع کادر</label>
          <select
            id="advancement-frame"
            class="select"
            value={frameDraft}
            onchange={(e) => commitFrame((e.currentTarget as HTMLSelectElement).value as AdvancementFrame)}
            data-testid="advancement-frame"
          >
            {#each FRAMES as f (f.id)}<option value={f.id}>{f.label}</option>{/each}
          </select>
          <span class="hint">{frameMeta.hint}</span>
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="advancement-reward-xp">تجربهٔ جایزه</label>
          <input
            id="advancement-reward-xp"
            class="input"
            type="number"
            min="0"
            max="10000"
            value={rewardXpDraft}
            onchange={(e) => commitXp((e.currentTarget as HTMLInputElement).value)}
            data-testid="advancement-reward-xp"
          />
          <span class="hint">بین ۰ تا ۱۰۰۰۰ تجربه؛ صفر یعنی تجربه‌ای داده نشه.</span>
          {#each issuesFor('rewardXp') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="advancement-reward-xp-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label>دستورهای ساختی که جایزه باز می‌کنه</label>
          {#if recipeOptions.length === 0}
            <span class="hint">هنوز دستور ساختی توی پروژه نداری.</span>
          {:else}
            <div class="recipe-list">
              {#each recipeOptions as recipe, ri (recipe)}
                <label class="recipe-check">
                  <input
                    type="checkbox"
                    checked={rewardRecipesDraft.includes(recipe)}
                    onchange={() => toggleRecipe(recipe)}
                    data-testid={`advancement-recipe-${ri}`}
                  />
                  <span class="ltr mono">{recipe}</span>
                </label>
              {/each}
            </div>
          {/if}
          {#each issuesFor('rewardRecipes') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="advancement-reward-recipe-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card sync-card" data-testid="advancement-sync-note">
      <div class="section-title">دیتاپک سمت سرور، نمایش سمت بازیکن</div>
      <p>
        <strong>سرور</strong> شرط دستاورد رو با تریگرهای خود بازی چک می‌کنه و جایزه رو می‌ده؛
        <strong>بازیکن</strong> کادر، آیکون و اسم دستاورد رو از فایل زبان می‌بینه. دستورهای ساخت توی جایزه‌ها
        وقتی دستاورد ثبت بشه خودکار برای بازیکن باز می‌شن.
      </p>
    </section>

    <section class="card" data-testid="advancement-export-section">
      <div class="section-title">فایل‌های خروجی این دستاورد</div>
      <div class="file-list">
        <code class="file-chip ltr mono">data/{modId}/advancement/{advPath}.json</code>
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/registry/ModAdvancements.java</code>
        <code class="file-chip ltr mono">assets/{modId}/lang/fa_ir.json + en_us.json</code>
      </div>
    </section>
  </div>
{/if}

<style>
  .advancement-panel {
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
  .adv-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: linear-gradient(145deg, rgba(156, 123, 255, 0.1), rgba(255, 209, 102, 0.05));
    text-align: right;
  }
  .adv-head h3 {
    margin: 0;
    font-size: 14px;
  }
  .a-ico {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 10px;
    background: rgba(156, 123, 255, 0.16);
    color: #cbb7ff;
  }
  .adv-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .pill {
    padding: 3px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.04);
    font-size: 11px;
  }
  .pill.accent {
    border-color: rgba(156, 123, 255, 0.45);
    color: #d8c8ff;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.025);
    text-align: right;
  }
  .section-title {
    font-size: 12.5px;
    font-weight: 700;
  }
  .hint {
    font-size: 11px;
    color: var(--muted);
    line-height: 1.7;
  }
  .warn-hint {
    color: #ffc66d;
  }
  .two-col {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .field label {
    font-size: 11px;
    color: var(--muted);
  }
  .field-error {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
    color: #ff8e8e;
    line-height: 1.6;
  }
  .tree-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .tree-row {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 6px 8px 6px calc(8px + var(--depth, 0) * 16px);
    border: 1px solid transparent;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.03);
    color: inherit;
    text-align: right;
    cursor: pointer;
    transition: background 0.15s ease, border-color 0.15s ease;
  }
  .tree-row:hover {
    background: rgba(156, 123, 255, 0.12);
  }
  .tree-row.active {
    border-color: rgba(156, 123, 255, 0.5);
    background: rgba(156, 123, 255, 0.16);
  }
  .tree-branch {
    color: #9c7bff;
    font-size: 12px;
  }
  .tree-ico {
    display: grid;
    place-items: center;
    color: #ffd166;
  }
  .tree-name {
    font-size: 12px;
    font-weight: 600;
  }
  .tree-id {
    margin-inline-start: auto;
    overflow-wrap: anywhere;
    word-break: break-all;
    text-align: left;
  }
  .preview-card {
    background: linear-gradient(160deg, rgba(45, 35, 62, 0.65), rgba(24, 20, 32, 0.55));
  }
  .preview-top {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .trophy-tile {
    display: grid;
    place-items: center;
    width: 54px;
    height: 54px;
    border-radius: 14px;
    background: radial-gradient(circle at 35% 30%, rgba(255, 209, 102, 0.35), rgba(156, 123, 255, 0.18));
    border: 1px solid rgba(255, 209, 102, 0.35);
    color: #ffe3a3;
    flex: 0 0 auto;
  }
  .pv-title {
    font-size: 14px;
    font-weight: 700;
  }
  .pv-desc {
    font-size: 11.5px;
    color: var(--muted);
    line-height: 1.7;
    margin-top: 2px;
  }
  .pv-keys {
    margin-top: 3px;
    overflow-wrap: anywhere;
    word-break: break-all;
    max-width: 100%;
  }
  .frame-badge {
    align-self: flex-start;
    padding: 3px 8px;
    border-radius: 999px;
    font-size: 10.5px;
    border: 1px solid var(--border);
    white-space: nowrap;
  }
  .frame-task {
    color: #d8c8ff;
    border-color: rgba(156, 123, 255, 0.45);
  }
  .frame-goal {
    color: #ffe3a3;
    border-color: rgba(255, 209, 102, 0.45);
  }
  .frame-challenge {
    color: #ffb1b1;
    border-color: rgba(255, 107, 107, 0.5);
  }
  .pv-rows {
    display: grid;
    gap: 4px;
    font-size: 11.5px;
    line-height: 1.7;
  }
  .pv-k {
    color: var(--muted);
  }
  .json-details summary {
    font-size: 11px;
    color: var(--muted);
    cursor: pointer;
  }
  .json-preview {
    margin: 6px 0 0;
    padding: 8px;
    max-height: 190px;
    overflow: auto;
    border-radius: 10px;
    background: rgba(8, 6, 14, 0.6);
    border: 1px solid var(--border);
    font-size: 10.5px;
    line-height: 1.55;
    text-align: left;
    direction: ltr;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    word-break: break-word;
    max-width: 100%;
  }
  .recipe-list {
    display: grid;
    gap: 4px;
  }
  .recipe-check {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 6px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.03);
    font-size: 11px;
  }
  .sync-card p {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.8;
    color: var(--muted);
  }
  .file-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .file-chip {
    padding: 5px 7px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid var(--border);
    font-size: 10.5px;
    white-space: normal;
    overflow-wrap: anywhere;
    word-break: break-all;
    text-align: left;
    direction: ltr;
    max-width: 100%;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .grow {
    flex: 1 1 auto;
    min-width: 0;
  }
  .row.wrap {
    flex-wrap: wrap;
  }
  .btn.small {
    padding: 5px 9px;
    font-size: 11px;
  }
  .icon-btn.small-ico {
    width: 26px;
    height: 26px;
  }
  @media (max-width: 720px) {
    .two-col {
      grid-template-columns: 1fr;
    }
  }
</style>
