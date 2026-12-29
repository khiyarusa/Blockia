<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { t } from '../lib/i18n.svelte';
  import type { Node, TextureNode } from '../lib/types';
  import Icon from './Icon.svelte';
  import { api } from '../lib/bridge';
  import { getThumb, thumbCacheSize } from '../lib/thumbs';
  import { onMount } from 'svelte';
  import logoUrl from '../assets/brand/logo.svg';

  let query = $state('');
  let searchInput: HTMLInputElement | undefined = $state();
  let hits = $state<{ uuid: string; id: string; scoreOrder: number }[] | null>(null);
  let searchMs = $state(0);
  let searchSeq = 0;
  let filter = $state<'all' | 'item' | 'mob' | 'biome' | 'feature' | 'structure' | 'enchantment' | 'effect' | 'particle' | 'sound' | 'gui_screen' | 'machine' | 'profession' | 'crop' | 'fluid' | 'command' | 'advancement' | 'dimension' | 'config_key' | 'direct_java' | 'armor_set' | 'model' | 'block' | 'texture' | 'recipe' | 'loot_table' | 'tag_set'>('all');
  let creatingArmor = $state(false);
  let armorFa = $state('');
  let armorEn = $state('');
  let armorId = $state('');
  let armorIdTouched = $state(false);
  let armorAutoId = $state('');
  let armorError = $state<string | null>(null);
  let armorSuggestSeq = 0;
  let creatingMob = $state(false);
  let mobFa = $state('');
  let mobEn = $state('');
  let mobId = $state('');
  let mobIdTouched = $state(false);
  let mobError = $state<string | null>(null);
  let mobSuggestSeq = 0;

  const kinds = [
    { id: 'all', label: 'همه' },
    { id: 'item', label: 'آیتم‌ها' },
    { id: 'mob', label: 'موجودها' },
    { id: 'biome', label: 'بایوم‌ها' },
    { id: 'feature', label: 'فیچرهای دنیا' },
    { id: 'structure', label: 'سازه‌ها' },
    { id: 'enchantment', label: 'طلسم‌ها' },
    { id: 'effect', label: 'افکت‌ها' },
    { id: 'particle', label: 'ذره‌ها' },
    { id: 'sound', label: 'صداها' },
    { id: 'gui_screen', label: 'صفحه‌های رابط' },
    { id: 'machine', label: 'ماشین‌ها' },
    { id: 'profession', label: 'شغل‌ها و معامله‌ها' },
    { id: 'crop', label: 'گیاه‌ها' },
    { id: 'fluid', label: 'مایع‌ها' },
    { id: 'command', label: 'دستورها' },
    { id: 'advancement', label: 'دستاوردها' },
    { id: 'dimension', label: 'بعدها' },
    { id: 'config_key', label: 'تنظیمات' },
    { id: 'direct_java', label: 'جاوا' },
    { id: 'armor_set', label: 'زره‌ها' },
    { id: 'model', label: 'مدل‌ها' },
    { id: 'block', label: 'بلوک‌ها' },
    { id: 'texture', label: 'بافت‌ها' },
    { id: 'recipe', label: 'دستور ساخت' },
    { id: 'loot_table', label: 'لوت‌ها' },
    { id: 'tag_set', label: 'تگ‌ها' }
  ] as const;

  function faCount(n: number): string {
    return n.toLocaleString('fa-IR');
  }

  function textureOf(node: Node): TextureNode | null {
    if (!app.snapshot) return null;
    if (node.kind === 'texture') return node;
    if ((node.kind === 'item' || node.kind === 'block' || node.kind === 'mob') && node.textureRef) {
      const t = app.snapshot.project.nodes[node.textureRef];
      if (t && t.kind === 'texture') return t;
    }
    return null;
  }

  function errorsFor(uuid: string): number {
    if (!app.snapshot) return 0;
    return app.snapshot.validation.errors.filter((e) => e.nodeUuid === uuid).length;
  }

  $effect(() => {
    const q = query.trim();
    const kind = filter;
    const rev = app.snapshot?.revision ?? 0;
    if (!q) {
      hits = null;
      searchMs = 0;
      return;
    }
    const seq = ++searchSeq;
    const timer = setTimeout(async () => {
      try {
        const res = await api.search(q, kind);
        if (seq !== searchSeq) return;
        searchMs = res.tookMs;
        hits = res.results.map((h, i) => ({ uuid: h.uuid, id: h.id, scoreOrder: i }));
      } catch {
        if (seq === searchSeq) hits = null;
      }
    }, 55);
    void rev;
    return () => clearTimeout(timer);
  });

  onMount(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
        e.preventDefault();
        searchInput?.focus();
        searchInput?.select();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  function moveSelection(delta: number) {
    const list = filtered;
    if (list.length === 0) return;
    const idx = list.findIndex((n) => n.uuid === app.selectedUuid);
    const next = idx < 0 ? (delta > 0 ? 0 : list.length - 1) : (idx + delta + list.length) % list.length;
    const node = list[next];
    app.select(node.uuid);
    setTimeout(() => {
      document.querySelector<HTMLElement>(`[data-testid="obj-${nodeId(node)}"]`)?.scrollIntoView({ block: 'nearest' });
    }, 0);
  }

  function onSearchKey(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      moveSelection(1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      moveSelection(-1);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const list = filtered;
      const cur = list.find((n) => n.uuid === app.selectedUuid) ?? list[0];
      if (cur) openNode(cur);
    } else if (e.key === 'Escape') {
      query = '';
      searchInput?.blur();
    }
  }

  let filtered = $derived.by(() => {
    let nodes = app.sortedNodes();
    if (filter !== 'all') nodes = nodes.filter((n) => n.kind === filter);
    const q = query.trim().toLowerCase();
    if (q && hits) {
      const ordered: typeof nodes = [];
      for (const h of hits) {
        const n = app.node(h.uuid);
        if (n) ordered.push(n);
      }
      return ordered;
    }
    if (q) {
      nodes = nodes.filter((n) => {
        const name = nodeName(n).toLowerCase();
        return (
          name.includes(q) ||
          nodeId(n).toLowerCase().includes(q) ||
          n.kind.includes(q)
        );
      });
    }
    return nodes;
  });

  function nodeId(node: Node): string {
    if (node.kind === 'lang_entry') return node.key;
    if (node.kind === 'food_profile') return node.itemUuid;
    if (node.kind === 'tool_profile') return node.itemUuid;
    if (node.kind === 'config_key') return node.key;
    if (node.kind === 'direct_java') return node.className;
    return node.id;
  }

  function nodeName(node: Node): string {
    if (node.kind === 'item' || node.kind === 'block') {
      return node.nameFa || node.nameEn || node.id;
    }
    if (node.kind === 'armor_set') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'model' || node.kind === 'loot_table') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'tag_set') return node.id;
    if (node.kind === 'creative_tab') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'mob') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'biome') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'feature') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'structure') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'enchantment') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'effect') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'particle') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'sound') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'gui_screen') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'machine') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'crop') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'fluid') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'command') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'advancement') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'dimension') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'config_key') return node.nameFa || node.nameEn || node.key;
    if (node.kind === 'direct_java') return `${node.className}.java`;
    if (node.kind === 'lang_entry') return node.key;
    if (node.kind === 'food_profile') return 'غذا';
    if (node.kind === 'tool_profile') return 'ابزار';
    return node.id;
  }

  function kindLabel(node: Node): string {
    switch (node.kind) {
      case 'item':
        return 'آیتم';
      case 'block':
        return 'بلوک';
      case 'texture':
        return 'بافت';
      case 'recipe':
        return 'دستور ساخت';
      case 'lang_entry':
        return 'متن زبان';
      case 'food_profile':
        return 'غذا';
      case 'tool_profile':
        return 'ابزار';
      case 'armor_set':
        return 'زره کامل';
      case 'model':
        return 'مدل';
      case 'loot_table':
        return 'جدول لوت';
      case 'tag_set':
        return 'تگ';
      case 'creative_tab':
        return 'تب کریتیو';
      case 'mob':
        return 'موجود';
      case 'biome':
        return 'بایوم';
      case 'feature':
        return 'فیچر دنیا';
      case 'structure':
        return 'سازه';
      case 'enchantment':
        return 'طلسم';
      case 'effect':
        return 'افکت';
      case 'particle':
        return 'ذره';
      case 'sound':
        return 'صدا';
      case 'gui_screen':
        return 'صفحهٔ رابط';
      case 'machine':
        return 'ماشین';
      case 'redstone':
        return 'ردستون';
      case 'profession':
        return 'شغل و معامله';
      case 'crop':
        return 'گیاه';
      case 'fluid':
        return 'مایع';
      case 'command':
        return 'دستور';
      case 'advancement':
        return 'دستاورد';
      case 'dimension':
        return 'بعد';
      case 'config_key':
        return 'تنظیم';
      case 'direct_java':
        return 'جاوا';
    }
  }

  function openNode(node: Node) {
    app.select(node.uuid);
    if (node.kind === 'item') app.open('item');
    else if (node.kind === 'block') app.open('block');
    else if (node.kind === 'texture') app.open('painter');
    else if (node.kind === 'recipe') app.open('recipe');
    else if (node.kind === 'armor_set') app.open('armor');
    else if (node.kind === 'model') app.open('model');
    else if (node.kind === 'loot_table') app.open('loot');
    else if (node.kind === 'tag_set') app.open('tags');
    else if (node.kind === 'creative_tab') app.open('tabs');
    else if (node.kind === 'mob') app.open('mobs');
    else if (node.kind === 'biome') app.open('biomes');
    else if (node.kind === 'feature') app.open('features');
    else if (node.kind === 'structure') app.open('structures');
    else if (node.kind === 'enchantment') app.open('enchantments');
    else if (node.kind === 'effect') app.open('effects');
    else if (node.kind === 'particle') app.open('particles');
    else if (node.kind === 'sound') app.open('sounds');
    else if (node.kind === 'gui_screen') app.open('guis');
    else if (node.kind === 'machine') app.open('machines');
    else if (node.kind === 'profession') app.open('professions');
    else if (node.kind === 'crop') app.open('crops');
    else if (node.kind === 'fluid') app.open('fluids');
    else if (node.kind === 'command') app.open('commands');
    else if (node.kind === 'advancement') app.open('advancements');
    else if (node.kind === 'dimension') app.open('dimensions');
    else if (node.kind === 'config_key') app.open('config');
    else if (node.kind === 'direct_java') app.open('java');
  }

  async function createQuickModel() {
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const existing = app.sortedNodes().filter((n) => n.kind === 'model').length;
    const id = `${modId}:box_model_${existing + 1}`;
    const outcome = await app.runCommand({
      cmd: 'CreateModel',
      id,
      nameFa: `مدل جعبه‌ای ${existing + 1}`,
      nameEn: `Box Model ${existing + 1}`,
      parent: 'minecraft:block/cube_all',
      textureRef: null
    });
    if (outcome?.createdNodes?.[0]) {
      app.select(outcome.createdNodes[0]);
      app.open('model');
    }
  }

  async function suggestArmorId() {
    const seq = ++armorSuggestSeq;
    const name = armorFa.trim() || armorEn.trim();
    if (!name || armorIdTouched) return;
    try {
      const res = await api.suggestId(name, 'armor');
      if (seq === armorSuggestSeq && !armorIdTouched && (armorId === '' || armorId === armorAutoId)) {
        armorId = res.suggestion;
        armorAutoId = res.suggestion;
      }
    } catch {
      // optional helper
    }
  }

  async function createArmor() {
    armorError = null;
    const id = armorId.trim() || `${app.snapshot?.project.meta.modId ?? 'mod'}:armor_set`;
    const outcome = await app.runCommand({
      cmd: 'CreateArmorSet',
      id,
      nameFa: armorFa.trim() || 'زرهٔ تازه',
      nameEn: armorEn.trim() || 'New Armor',
      defense: null,
      toughness: null,
      knockbackResistance: null,
      equipSound: null,
      textureRef: null
    });
    if (!outcome) {
      armorError = app.errorField?.message ?? 'ساختن زره نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    creatingArmor = false;
    armorFa = '';
    armorEn = '';
    armorId = '';
    armorIdTouched = false;
    armorAutoId = '';
    if (uuid) {
      app.select(uuid);
      app.open('armor');
    }
  }

  async function suggestMobId() {
    const seq = ++mobSuggestSeq;
    const name = mobFa.trim() || mobEn.trim();
    if (!name || mobIdTouched) return;
    try {
      const res = await api.suggestId(name, 'mob');
      if (seq === mobSuggestSeq && !mobIdTouched) mobId = res.suggestion;
    } catch {
      // optional helper
    }
  }

  async function createMob() {
    mobError = null;
    const id = mobId.trim() || `${app.snapshot?.project.meta.modId ?? 'mod'}:mob`;
    const outcome = await app.runCommand({
      cmd: 'CreateMob',
      id,
      nameFa: mobFa.trim() || 'موجود تازه',
      nameEn: mobEn.trim() || 'New Mob',
      behavior: 'neutral',
      maxHealth: null,
      width: null,
      height: null,
      textureRef: null
    });
    if (!outcome) {
      mobError = app.errorField?.message ?? 'ساختن موجود نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    creatingMob = false;
    mobFa = '';
    mobEn = '';
    mobId = '';
    mobIdTouched = false;
    if (uuid) {
      app.select(uuid);
      app.open('mobs');
    }
  }
</script>

<div class="panel-body">
  {#if app.snapshot && app.sortedNodes().length === 0}
    <div class="empty">
      <div class="empty-art">
        <img src={logoUrl} alt="" width="46" height="46" />
      </div>
      <h3>{t('اینجا خالیه، ولی آماده‌ست!')}</h3>
      <p>{t('اولین آیتم یا بلوکت رو بساز؛ بافت و دستور ساخت هم بعدش میان.')}</p>
      <div class="row wrap" style="justify-content:center">
        <button class="btn primary" onclick={() => app.loadDemo()}>
          <Icon name="sparkle" size={15} />
          {t('پروژهٔ نمونه')}
        </button>
        <button class="btn" onclick={() => (app.screen = 'settings')}>
          <Icon name="keyboard" size={15} />
          {t('میانبرها')}
        </button>
      </div>
      <p class="faint tiny">{t('پروژهٔ نمونه یه آیتم، یه بلوک، بافت و دستور ساخت آماده داره.')}</p>
    </div>
  {:else}
    <div class="search-row armor-actions">
      <div class="search">
        <Icon name="search" size={15} />
        <input
          class="input"
          type="search"
          placeholder={t('دنبال چی می‌گردی؟ (Ctrl+F)')}
          bind:value={query}
          bind:this={searchInput}
          onkeydown={onSearchKey}
          data-testid="global-search"
          aria-label={t('جست‌وجوی شیءها')}
        />
      </div>
      <button class="btn small primary" onclick={() => (creatingMob = !creatingMob)} data-testid="new-mob">
        <Icon name="mob" size={13} />
        {t('موجود')}
      </button>
      <button class="btn small" onclick={() => (creatingArmor = !creatingArmor)} data-testid="new-armor">
        <Icon name="armor" size={13} />
        {t('زره کامل')}
      </button>
      <button class="btn small" onclick={createQuickModel} data-testid="new-model" title={t('مدل')}>
        <Icon name="model" size={13} />
        {t('مدل')}
      </button>
    </div>
    {#if creatingMob}
      <div class="armor-create" data-testid="mob-create-card">
        <div class="field">
          <label for="mob-new-fa">اسم فارسی موجود</label>
          <input id="mob-new-fa" class="input" bind:value={mobFa} oninput={suggestMobId} data-testid="new-mob-fa" placeholder="گولم آتش" />
        </div>
        <div class="field">
          <label for="mob-new-en">اسم انگلیسی موجود</label>
          <input id="mob-new-en" class="input ltr" bind:value={mobEn} oninput={suggestMobId} data-testid="new-mob-en" placeholder="Fire Golem" />
        </div>
        <div class="field">
          <label for="mob-new-id">شناسهٔ موجود <span class="faint">(تخم اسپاون خودکار ساخته می‌شه)</span></label>
          <input id="mob-new-id" class="input ltr mono" bind:value={mobId} oninput={() => (mobIdTouched = true)} data-testid="new-mob-id" />
        </div>
        {#if mobError}
          <div class="field-error"><Icon name="warning" size={12} /> {mobError}</div>
        {/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createMob} disabled={app.busy} data-testid="create-mob-submit">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creatingMob = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}
    {#if creatingArmor}
      <div class="armor-create" data-testid="armor-create-card">
        <div class="field">
          <label for="armor-new-fa">اسم فارسی زره</label>
          <input id="armor-new-fa" class="input" bind:value={armorFa} oninput={suggestArmorId} data-testid="new-armor-fa" placeholder="زرهٔ یخی" />
        </div>
        <div class="field">
          <label for="armor-new-en">اسم انگلیسی زره</label>
          <input id="armor-new-en" class="input ltr" bind:value={armorEn} oninput={suggestArmorId} data-testid="new-armor-en" placeholder="Ice Armor" />
        </div>
        <div class="field">
          <label for="armor-new-id">شناسهٔ زره <span class="faint">(۴ تکه خودکار ساخته می‌شه)</span></label>
          <input id="armor-new-id" class="input ltr mono" bind:value={armorId} oninput={() => (armorIdTouched = true)} data-testid="new-armor-id" />
        </div>
        {#if armorError}
          <div class="field-error" data-testid="armor-create-error"><Icon name="warning" size={12} /> {armorError}</div>
        {/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createArmor} disabled={app.busy} data-testid="create-armor-submit">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creatingArmor = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}
    <div class="chips" role="tablist" aria-label={t('نوع شیء')}>
      {#each kinds as k (k.id)}
        <button
          class="chip"
          class:active={filter === k.id}
          role="tab"
          aria-selected={filter === k.id}
          onclick={() => (filter = k.id)}
        >
          {t(k.label)}
        </button>
      {/each}
    </div>
    <div class="list-head">
      <span data-testid="search-count">{faCount(filtered.length)} {t('شیء')}</span>
      {#if query.trim()}
        <span class="faint" data-testid="search-time">{t('جست‌وجوی Rust:')} {searchMs.toLocaleString('fa-IR', { maximumFractionDigits: 2 })} {t('میلی‌ثانیه')}</span>
      {:else}
        <span class="faint">{t('↑↓ جابه‌جایی · Enter باز کردن · Ctrl+F جست‌وجو')}</span>
      {/if}
    </div>
    <div class="list">
      {#each filtered as node (node.uuid)}
        {@const tex = textureOf(node)}
        {@const errs = errorsFor(node.uuid)}
        <button
          class="obj"
          class:selected={app.selectedUuid === node.uuid}
          onclick={() => openNode(node)}
          data-kind={node.kind}
          data-testid={`obj-${nodeId(node)}`}
        >
          <div class="thumb">
            {#if tex}
              <img class="thumb-img" src={getThumb(tex)} alt="" width="40" height="40" data-thumb-cache={thumbCacheSize()} />
            {:else if node.kind === 'recipe'}
              <div class="recipe-mini" aria-hidden="true">
                {#each node.grid as cell}
                  <span class:filled={!!cell}></span>
                {/each}
              </div>
            {:else if node.kind === 'mob'}
              <Icon name="mob" size={22} />
            {:else if node.kind === 'biome'}
              <Icon name="biome" size={22} />
            {:else if node.kind === 'feature'}
              <Icon name="feature" size={22} />
            {:else if node.kind === 'structure'}
              <Icon name="structure" size={22} />
            {:else if node.kind === 'enchantment'}
              <Icon name="enchant" size={22} />
            {:else if node.kind === 'effect'}
              <Icon name="effect" size={22} />
            {:else if node.kind === 'particle'}
              <Icon name="particle" size={22} />
            {:else if node.kind === 'sound'}
              <Icon name="sound" size={22} />
            {:else if node.kind === 'gui_screen'}
              <Icon name="gui" size={22} />
            {:else if node.kind === 'machine'}
              <Icon name="machine" size={22} />
            {:else if node.kind === 'crop'}
              <Icon name="crop" size={22} />
            {:else if node.kind === 'fluid'}
              <Icon name="fluid" size={22} />
            {:else if node.kind === 'command'}
              <Icon name="command" size={22} />
            {:else if node.kind === 'advancement'}
              <Icon name="advancement" size={22} />
            {:else if node.kind === 'dimension'}
              <Icon name="dimension" size={22} />
            {:else if node.kind === 'config_key'}
              <Icon name="config" size={22} />
            {:else if node.kind === 'direct_java'}
              <Icon name="java" size={22} />
            {:else if node.kind === 'armor_set'}
              <Icon name="armor" size={22} />
            {:else if node.kind === 'model'}
              <Icon name="model" size={22} />
            {:else if node.kind === 'loot_table'}
              <Icon name="loot" size={22} />
            {:else if node.kind === 'tag_set'}
              <Icon name="tag" size={22} />
            {:else}
              <Icon name={node.kind === 'block' ? 'block' : node.kind === 'lang_entry' ? 'book' : 'item'} size={22} />
            {/if}
          </div>
          <div class="meta">
            <div class="name ellipsis">{nodeName(node)}</div>
            <div class="id ltr mono ellipsis">{nodeId(node)}</div>
          </div>
          <div class="side">
            <span class="pill">{t(kindLabel(node))}</span>
            {#if errs > 0}
              <span class="pill danger" title="این شیء یه ایراد داره">
                <Icon name="warning" size={11} />
                {faCount(errs)}
              </span>
            {/if}
          </div>
          <span class="chev"><Icon name="external" size={13} /></span>
        </button>
      {/each}
      {#if filtered.length === 0}
        <div class="no-result">
          <Icon name="search" size={20} />
          <p>چیزی با این اسم پیدا نشد. یه اسم دیگه امتحان کن.</p>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .panel-body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    min-height: 0;
    height: 100%;
    overflow: hidden;
  }
  .search-row {
    flex: 0 0 auto;
  }
  .armor-actions {
    display: flex;
    align-items: stretch;
    gap: 6px;
  }
  .armor-actions .search {
    flex: 1 1 auto;
    min-width: 0;
  }
  .armor-actions .btn {
    flex: 0 0 auto;
    white-space: nowrap;
  }
  .armor-create {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 9px;
    border-radius: 11px;
    border: 1px solid rgba(255, 180, 84, 0.32);
    background: rgba(255, 180, 84, 0.06);
    flex: 0 0 auto;
  }
  .armor-create .field label {
    font-size: 10.5px;
    color: var(--muted);
  }
  .search {
    display: flex;
    align-items: center;
    gap: 6px;
    padding-inline-start: 8px;
    color: var(--muted);
    background: rgba(5, 9, 15, 0.45);
    border: 1px solid var(--border);
    border-radius: 10px;
  }
  .search .input {
    border: none;
    background: transparent;
    box-shadow: none;
    padding-inline-start: 2px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    flex: 0 0 auto;
  }
  .chip {
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    border-radius: 99px;
    padding: 3px 9px;
    font-size: 11px;
    line-height: 1.5;
    transition: all var(--t-fast) var(--ease);
  }
  .chip:hover {
    color: var(--text);
    border-color: var(--border-strong);
  }
  .chip.active {
    color: var(--accent);
    border-color: rgba(255, 180, 84, 0.4);
    background: var(--accent-soft);
  }
  .list-head {
    display: flex;
    justify-content: space-between;
    font-size: 10.5px;
    color: var(--muted);
    padding: 0 2px;
    flex: 0 0 auto;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    overflow-y: auto;
    min-height: 0;
    padding: 2px 2px 8px;
  }
  .obj {
    position: relative;
    display: grid;
    grid-template-columns: 42px minmax(0, 1fr) auto;
    align-items: center;
    gap: 9px;
    width: 100%;
    text-align: right;
    padding: 8px;
    border-radius: 11px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.022);
    color: var(--text);
    transition: border-color var(--t-fast) var(--ease), background var(--t-fast) var(--ease),
      transform var(--t-fast) var(--ease);
  }
  .obj:hover {
    background: rgba(255, 255, 255, 0.05);
    border-color: var(--border-strong);
    transform: translateX(-2px);
  }
  .obj.selected {
    border-color: rgba(255, 180, 84, 0.48);
    background: var(--accent-soft);
  }
  .thumb {
    width: 42px;
    height: 42px;
    display: grid;
    place-items: center;
    border-radius: 9px;
    background: radial-gradient(circle at 40% 30%, #202b3c, #111822);
    border: 1px solid var(--border);
    color: var(--accent);
    overflow: hidden;
  }
  .meta {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .name {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
  }
  .id {
    color: var(--faint);
    font-size: 10px;
  }
  .side {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 3px;
  }
  .chev {
    position: absolute;
    left: 5px;
    bottom: 5px;
    color: var(--faint);
    opacity: 0;
    transition: opacity var(--t-fast) var(--ease);
  }
  .obj:hover .chev {
    opacity: 1;
  }
  .recipe-mini {
    display: grid;
    grid-template-columns: repeat(3, 5px);
    gap: 2px;
  }
  .recipe-mini span {
    width: 5px;
    height: 5px;
    border-radius: 1px;
    background: rgba(255, 255, 255, 0.1);
  }
  .recipe-mini span.filled {
    background: var(--accent);
  }
  .no-result,
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 8px;
    padding: 26px 14px;
    color: var(--muted);
  }
  .empty {
    justify-content: center;
    flex: 1;
  }
  .empty-art {
    width: 76px;
    height: 76px;
    border-radius: 22px;
    display: grid;
    place-items: center;
    background: radial-gradient(circle at 35% 25%, #2b3344, #121a26);
    border: 1px solid var(--border);
    box-shadow: 0 16px 30px rgba(0, 0, 0, 0.35);
  }
  .empty h3 {
    margin: 4px 0 0;
    font-size: 15px;
    color: var(--text);
  }
  .empty p {
    margin: 0;
    font-size: 12px;
    max-width: 230px;
  }
  .tiny {
    font-size: 10.5px;
  }

  .thumb-img {
    width: 40px;
    height: 40px;
    display: block;
    image-rendering: pixelated;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: #0a0e14;
    flex: 0 0 auto;
  }
</style>
