<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { t } from '../lib/i18n.svelte';
  import type { Node, ValidationIssue } from '../lib/types';
  import Icon from './Icon.svelte';

  let filter = $state<'all' | 'errors' | 'warnings'>('all');

  interface Group {
    uuid: string | null;
    title: string;
    subtitle: string;
    kindFa: string;
    issues: ValidationIssue[];
    errors: number;
    warnings: number;
  }

  function kindFa(node: Node | null): string {
    if (!node) return 'پروژه';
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

  function nodeTitle(node: Node | null): string {
    if (!node) return 'کل پروژه';
    if (node.kind === 'item' || node.kind === 'block' || node.kind === 'armor_set' || node.kind === 'model' || node.kind === 'loot_table') {
      return node.nameFa || node.nameEn || node.id;
    }
    if (node.kind === 'tag_set') {
      return node.id;
    }
    if (node.kind === 'direct_java') return node.className;
    if (node.kind === 'creative_tab' || node.kind === 'mob' || node.kind === 'biome' || node.kind === 'feature' || node.kind === 'structure' || node.kind === 'enchantment' || node.kind === 'effect' || node.kind === 'particle' || node.kind === 'sound' || node.kind === 'gui_screen' || node.kind === 'machine' || node.kind === 'profession' || node.kind === 'crop' || node.kind === 'fluid' || node.kind === 'command' || node.kind === 'advancement' || node.kind === 'dimension' || node.kind === 'config_key') return node.nameFa || node.nameEn || (node.kind === 'config_key' ? node.key : '');
    if (node.kind === 'lang_entry') return node.key || 'متن زبان';
    if (node.kind === 'food_profile') {
      const parent = app.node(node.itemUuid);
      return parent && parent.kind === 'item'
        ? `${parent.nameFa || parent.nameEn || parent.id} · غذا`
        : 'غذا';
    }
    if (node.kind === 'tool_profile') {
      const parent = app.node(node.itemUuid);
      return parent && parent.kind === 'item'
        ? `${parent.nameFa || parent.nameEn || parent.id} · ابزار`
        : 'ابزار';
    }
    return node.id;
  }

  function nodeId(node: Node | null): string {
    if (!node) return 'project';
    if (node.kind === 'lang_entry') return node.key;
    if (node.kind === 'food_profile') return 'food_profile';
    if (node.kind === 'tool_profile') return 'tool_profile';
    if (node.kind === 'config_key') return node.key;
    if (node.kind === 'direct_java') return node.className;
    return node.id;
  }

  function screenFor(node: Node | null): 'item' | 'armor' | 'model' | 'loot' | 'tags' | 'tabs' | 'mobs' | 'biomes' | 'features' | 'structures' | 'enchantments' | 'effects' | 'particles' | 'sounds' | 'guis' | 'machines' | 'crops' | 'fluids' | 'commands' | 'advancements' | 'dimensions' | 'config' | 'java' | 'block' | 'painter' | 'recipe' | 'objects' {
    if (!node) return 'objects';
    switch (node.kind) {
      case 'item':
      case 'food_profile':
      case 'tool_profile':
        return 'item';
      case 'armor_set':
        return 'armor';
      case 'model':
        return 'model';
      case 'loot_table':
        return 'loot';
      case 'tag_set':
        return 'tags';
      case 'creative_tab':
        return 'tabs';
      case 'mob':
        return 'mobs';
      case 'biome':
        return 'biomes';
      case 'feature':
        return 'features';
      case 'structure':
        return 'structures';
      case 'enchantment':
        return 'enchantments';
      case 'effect':
        return 'effects';
      case 'particle':
        return 'particles';
      case 'sound':
        return 'sounds';
      case 'gui_screen':
        return 'guis';
      case 'machine':
        return 'machines';
      case 'crop':
        return 'crops';
      case 'fluid':
        return 'fluids';
      case 'command':
        return 'commands';
      case 'advancement':
        return 'advancements';
      case 'dimension':
        return 'dimensions';
      case 'config_key':
        return 'config';
      case 'direct_java':
        return 'java';
      case 'block':
        return 'block';
      case 'texture':
        return 'painter';
      case 'recipe':
        return 'recipe';
      default:
        return 'objects';
    }
  }

  const fieldLabels: Record<string, string> = {
    nameFa: 'اسم فارسی',
    nameEn: 'اسم انگلیسی',
    id: 'شناسه',
    maxStack: 'تعداد در دسته',
    maxHealth: 'جان موجود',
    attackDamage: 'قدرت حمله',
    movementSpeed: 'سرعت راه رفتن',
    armor: 'زره',
    knockbackResistance: 'مقاومت به پرتاب',
    width: 'عرض هیت‌باکس',
    height: 'ارتفاع هیت‌باکس',
    eyeHeight: 'ارتفاع چشم',
    ambientSound: 'صدای محیطی',
    hurtSound: 'صدای آسیب',
    deathSound: 'صدای مرگ',
    tooltipColor: 'رنگ اسم',
    textureRef: 'بافت',
    creativeTab: 'تب خلاقیت',
    lore: 'توضیح آیتم',
    hardness: 'سختی',
    resistance: 'مقاومت',
    light: 'نور',
    shape: 'شکل',
    tags: 'تگ‌ها',
    lootRef: 'جدول لوت',
    mapColor: 'رنگ نقشه',
    blockstateProps: 'حالت‌های بلوک',
    provenance: 'منبع بافت',
    palette: 'پالت رنگ',
    size: 'اندازه',
    pixels: 'پیکسل‌ها',
    grid: 'جدول ساخت',
    result: 'نتیجه',
    resultCount: 'تعداد خروجی',
    key: 'کلید متن',
    fa: 'ترجمهٔ فارسی',
    'meta.modId': 'شناسهٔ مود',
    'meta.name': 'اسم مود',
    'meta.version': 'نسخه',
    'meta.license': 'مجوز',
    'meta.authors': 'سازنده‌ها',
    'meta.description': 'توضیحات',
    hunger: 'گرسنگی',
    saturation: 'سیری پنهان',
    eatTicks: 'مدت خوردن',
    alwaysEdible: 'همیشه قابل خوردن',
    effects: 'افکت‌های غذا',
    containerReturn: 'ظرف باقی‌مانده',
    animation: 'حرکت خوردن',
    sound: 'صدای خوردن',
    consumeParticles: 'ذره‌های خوردن',
    kind: 'نوع ابزار',
    tier: 'جنس ابزار',
    miningSpeed: 'سرعت کنده‌کاری',
    durability: 'دوام',
    enchantability: 'شانس جادویی',
    attackSpeed: 'سرعت حمله',
    repairIngredient: 'آیتم تعمیر',
    itemUuid: 'آیتم',
    trimStartMs: 'شروع برش',
    trimEndMs: 'پایان برش',
    fadeInMs: 'محو شدن اول',
    fadeOutMs: 'محو شدن آخر',
    volume: 'صدای پیش‌فرض',
    pitch: 'زیر و بمی',
    subtitleFa: 'زیرنویس فارسی',
    subtitleEn: 'زیرنویس انگلیسی',
    musicDisc: 'دیسک موسیقی',
    discComparatorOutput: 'خروجی مقایسه‌گر',
    wireBlockUuid: 'اتصال به بلوک',
    oggBase64: 'فایل OGG',
    cols: 'تعداد ستون‌ها',
    rows: 'تعداد ردیف‌ها',
    slots: 'خانه‌ها',
    backgroundRef: 'بافت پس‌زمینه',
    playerInventory: 'کیف بازیکن',
    shiftClickRules: 'قوانین شیفت‌کلیک',
    slotIndex: 'ایندکس خانه',
    col: 'ستون',
    row: 'ردیف',
    slotCount: 'تعداد خانه‌ها',
    inputSlot: 'خانهٔ ورودی',
    fuelSlot: 'خانهٔ سوخت',
    outputSlot: 'خانهٔ خروجی',
    processes: 'دستورهای پردازش',
    fuelItem: 'آیتم سوخت',
    fuelBurnTicks: 'مدت سوختن',
    redstoneMode: 'حالت ردستون',
    comparator: 'مقایسه‌گر',
    persistence: 'ذخیره‌سازی',
    guiRef: 'صفحهٔ رابط',
    preset: 'نوع ماشین'
  };

  const report = $derived(app.snapshot?.validation ?? { errors: [], warnings: [] });
  const totalErrors = $derived(report.errors.length);
  const totalWarnings = $derived(report.warnings.length);

  const visibleIssues = $derived.by(() => {
    if (filter === 'errors') return report.errors;
    if (filter === 'warnings') return report.warnings;
    return [...report.errors, ...report.warnings];
  });

  const groups = $derived.by(() => {
    const map = new Map<string, Group>();
    for (const issue of visibleIssues) {
      const key = issue.nodeUuid ?? '__project__';
      if (!map.has(key)) {
        const node = issue.nodeUuid ? app.node(issue.nodeUuid) : null;
        map.set(key, {
          uuid: issue.nodeUuid ?? null,
          title: nodeTitle(node),
          subtitle: nodeId(node),
          kindFa: kindFa(node),
          issues: [],
          errors: 0,
          warnings: 0
        });
      }
      const g = map.get(key)!;
      g.issues.push(issue);
      if (issue.severity === 'error') g.errors += 1;
      else g.warnings += 1;
    }
    return [...map.values()].sort((a, b) => {
      const ea = a.errors > 0 ? 0 : 1;
      const eb = b.errors > 0 ? 0 : 1;
      if (ea !== eb) return ea - eb;
      if (b.issues.length !== a.issues.length) return b.issues.length - a.issues.length;
      return a.title.localeCompare(b.title);
    });
  });

  const fixable = $derived(visibleIssues.filter((i) => i.fix));

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }

  function parentTarget(node: Node | null): string | null {
    if (node && (node.kind === 'food_profile' || node.kind === 'tool_profile')) {
      return node.itemUuid;
    }
    return node ? node.uuid : null;
  }

  function goToNode(group: Group) {
    if (!group.uuid) return;
    const node = app.node(group.uuid);
    const target = parentTarget(node);
    if (!target) return;
    app.select(target);
    app.open(screenFor(node));
  }

  function goToField(issue: ValidationIssue) {
    if (!issue.nodeUuid) {
      app.open('settings');
      return;
    }
    const node = app.node(issue.nodeUuid);
    const target = parentTarget(node);
    if (!target) return;
    app.select(target);
    app.open(screenFor(node));
    app.focusField(issue.field);
  }

  async function applyFix(issue: ValidationIssue) {
    if (!issue.fix) return;
    const out = await app.runTransaction(issue.fix.commands);
    if (out) app.notify('ok', `درست شد: ${issue.fix.labelFa}`);
  }

  async function fixAll() {
    const list = [...fixable];
    let done = 0;
    for (const issue of list) {
      if (!issue.fix) continue;
      const out = await app.runTransaction(issue.fix.commands);
      if (out) done += 1;
    }
    if (done > 0) app.notify('ok', `${fa(done)} مورد خودکار درست شد.`);
  }
</script>

<div class="panel-body">
  <div class="summary" data-testid="validation-summary">
    <div class="sum-card err" class:zero={totalErrors === 0}>
      <span class="sum-ico"><Icon name="warning" size={15} /></span>
      <div>
        <b>{fa(totalErrors)}</b>
        <span>ایراد جدی</span>
      </div>
    </div>
    <div class="sum-card warn" class:zero={totalWarnings === 0}>
      <span class="sum-ico"><Icon name="info" size={15} /></span>
      <div>
        <b>{fa(totalWarnings)}</b>
        <span>هشدار</span>
      </div>
    </div>
  </div>

  <div class="filter-row">
    <div class="chips" role="tablist" aria-label="فیلتر ایرادها">
      <button class="chip" class:active={filter === 'all'} onclick={() => (filter = 'all')}>
        همه
      </button>
      <button class="chip" class:active={filter === 'errors'} onclick={() => (filter = 'errors')}>
        ایرادها
      </button>
      <button
        class="chip"
        class:active={filter === 'warnings'}
        onclick={() => (filter = 'warnings')}
      >
        هشدارها
      </button>
    </div>
    {#if fixable.length > 0}
      <button class="btn small" onclick={fixAll} data-testid="validation-fix-all">
        <Icon name="sparkle" size={13} />
        درست کردن همه ({fa(fixable.length)})
      </button>
    {/if}
  </div>

  {#if groups.length === 0}
    <div class="clean" data-testid="validation-clean">
      <div class="clean-art"><Icon name="shield" size={28} /></div>
      <h3>همه‌چیز مرتبه!</h3>
      <p>
        {filter === 'errors'
          ? 'هیچ ایراد جدی‌ای نداری؛ حالا می‌تونی خیالت راحت باشه و خروجی بگیری.'
          : filter === 'warnings'
            ? 'هیچ هشداری نداری. بریم سراغ ساختن!'
            : 'هیچ ایراد و هشداری توی پروژه‌ت نیست. آفرین!'}
      </p>
    </div>
  {:else}
    <div class="groups" data-testid="validation-groups">
      {#each groups as group (group.uuid ?? 'project')}
        <section class="group" data-testid="validation-group">
          <header class="group-head">
            <div class="g-meta">
              <span class="kind-dot" class:project={!group.uuid}></span>
              <div class="g-text">
                <div class="g-title ellipsis">{group.title}</div>
                <div class="g-sub ltr mono ellipsis">{group.kindFa} · {group.subtitle}</div>
              </div>
            </div>
            <div class="g-actions">
              {#if group.errors > 0}
                <span class="pill danger">{fa(group.errors)}</span>
              {/if}
              {#if group.warnings > 0}
                <span class="pill warn">{fa(group.warnings)}</span>
              {/if}
              {#if group.uuid}
                <button
                  class="icon-btn"
                  onclick={() => goToNode(group)}
                  title="برو سراغ این شیء"
                  aria-label={`رفتن به ${group.title}`}
                >
                  <Icon name="external" size={14} />
                </button>
              {/if}
            </div>
          </header>

          <div class="issues">
            {#each group.issues as issue, idx (issue.code + issue.field + idx)}
              <article
                class="issue"
                class:error={issue.severity === 'error'}
                class:warning={issue.severity === 'warning'}
                data-testid="validation-issue"
                data-code={issue.code}
              >
                <div class="issue-top">
                  <span class="sev-ico">
                    <Icon
                      name={issue.severity === 'error' ? 'warning' : 'info'}
                      size={13}
                    />
                  </span>
                  <p class="issue-msg">{issue.messageFa}</p>
                </div>
                <div class="issue-meta">
                  <button
                    class="field-link"
                    onclick={() => goToField(issue)}
                    data-testid="issue-field-link"
                    title="برو سراغ همین فیلد"
                  >
                    <Icon name="pencil" size={11} />
                    فیلد: {fieldLabels[issue.field] ?? issue.field}
                    <code class="ltr mono">{issue.field}</code>
                  </button>
                  {#if issue.fix}
                    <button
                      class="btn small fix-btn"
                      onclick={() => applyFix(issue)}
                      data-testid="issue-fix"
                    >
                      <Icon name="check" size={12} />
                      {issue.fix.labelFa}
                    </button>
                  {/if}
                </div>
                <details class="tech">
                  <summary>جزئیات فنی</summary>
                  <code class="ltr mono">{issue.code} · {issue.technical}</code>
                </details>
              </article>
            {/each}
          </div>
        </section>
      {/each}
    </div>
  {/if}
</div>

<style>
  .panel-body {
    height: 100%;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  .summary {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 7px;
    padding: 10px 10px 0;
  }
  .sum-card {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 9px;
    border-radius: 11px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .sum-card.err:not(.zero) {
    border-color: rgba(255, 133, 133, 0.32);
    background: var(--danger-soft);
  }
  .sum-card.warn:not(.zero) {
    border-color: rgba(255, 209, 102, 0.3);
    background: var(--warn-soft);
  }
  .sum-card.zero {
    border-color: rgba(102, 224, 176, 0.26);
    background: var(--ok-soft);
  }
  .sum-ico {
    width: 27px;
    height: 27px;
    display: grid;
    place-items: center;
    border-radius: 8px;
    color: var(--muted);
    background: rgba(255, 255, 255, 0.04);
  }
  .sum-card.err:not(.zero) .sum-ico {
    color: var(--danger);
  }
  .sum-card.warn:not(.zero) .sum-ico {
    color: var(--warn);
  }
  .sum-card.zero .sum-ico {
    color: var(--ok);
  }
  .sum-card b {
    display: block;
    font-size: 15px;
    line-height: 1.2;
  }
  .sum-card span {
    font-size: 10px;
    color: var(--muted);
  }
  .filter-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 8px 10px;
    flex-wrap: wrap;
  }
  .chips {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
  }
  .chip {
    padding: 3px 9px;
    border-radius: 99px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font-size: 11px;
    transition: all var(--t-fast) var(--ease);
  }
  .chip:hover {
    color: var(--text);
    border-color: var(--border-strong);
  }
  .chip.active {
    color: var(--accent);
    border-color: rgba(255, 180, 84, 0.35);
    background: var(--accent-soft);
  }
  .groups {
    flex: 1 1 auto;
    min-height: 0;
    overflow-y: auto;
    padding: 0 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 9px;
  }
  .group {
    border: 1px solid var(--border);
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.022);
    overflow: hidden;
    animation: group-in 180ms var(--ease);
  }
  .group-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 7px;
    padding: 7px 9px;
    border-bottom: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .g-meta {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
  }
  .kind-dot {
    width: 8px;
    height: 8px;
    border-radius: 3px;
    background: var(--accent);
    box-shadow: 0 0 9px var(--accent-glow);
    flex: 0 0 auto;
  }
  .kind-dot.project {
    background: var(--info);
    box-shadow: 0 0 9px rgba(124, 199, 255, 0.45);
  }
  .g-text {
    min-width: 0;
  }
  .g-title {
    font-size: 12px;
    font-weight: 600;
  }
  .g-sub {
    font-size: 9.5px;
    color: var(--faint);
    max-width: 190px;
  }
  .g-actions {
    display: flex;
    align-items: center;
    gap: 4px;
    flex: 0 0 auto;
  }
  .issues {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .issue {
    padding: 8px 9px;
    border-top: 1px solid rgba(160, 185, 214, 0.07);
  }
  .issue:first-child {
    border-top: none;
  }
  .issue-top {
    display: flex;
    align-items: flex-start;
    gap: 6px;
  }
  .sev-ico {
    margin-top: 2px;
    flex: 0 0 auto;
  }
  .issue.error .sev-ico {
    color: var(--danger);
  }
  .issue.warning .sev-ico {
    color: var(--warn);
  }
  .issue-msg {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.65;
    color: var(--text-soft);
    word-break: break-word;
  }
  .issue-meta {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 5px;
    margin-top: 6px;
  }
  .field-link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 7px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
    color: var(--muted);
    font-size: 10px;
    max-width: 100%;
    transition: all var(--t-fast) var(--ease);
  }
  .field-link:hover {
    color: var(--accent);
    border-color: rgba(255, 180, 84, 0.32);
    background: var(--accent-soft);
  }
  .field-link code {
    color: var(--faint);
    font-size: 9px;
  }
  .fix-btn {
    color: var(--ok);
    border-color: rgba(102, 224, 176, 0.3);
    background: var(--ok-soft);
  }
  .fix-btn:hover:not(:disabled) {
    background: rgba(102, 224, 176, 0.2);
    border-color: rgba(102, 224, 176, 0.45);
  }
  .tech {
    margin-top: 4px;
    font-size: 9.5px;
    color: var(--faint);
  }
  .tech summary {
    cursor: pointer;
    width: fit-content;
  }
  .tech code {
    display: block;
    margin-top: 3px;
    padding: 4px 6px;
    border-radius: 6px;
    background: rgba(0, 0, 0, 0.25);
    word-break: break-all;
    line-height: 1.5;
  }
  .clean {
    flex: 1 1 auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 7px;
    padding: 30px 20px;
    color: var(--muted);
  }
  .clean-art {
    width: 62px;
    height: 62px;
    border-radius: 18px;
    display: grid;
    place-items: center;
    color: var(--ok);
    background: var(--ok-soft);
    border: 1px solid rgba(102, 224, 176, 0.3);
    animation: floaty 5s ease-in-out infinite alternate;
  }
  .clean h3 {
    margin: 4px 0 0;
    font-size: 14px;
    color: var(--text);
  }
  .clean p {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.8;
    max-width: 230px;
  }
  @keyframes group-in {
    from {
      opacity: 0;
      transform: translateY(5px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }
  @keyframes floaty {
    from {
      transform: translateY(-4px);
    }
    to {
      transform: translateY(4px);
    }
  }
</style>
