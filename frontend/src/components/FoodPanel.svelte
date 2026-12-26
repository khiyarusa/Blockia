<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type { FoodProfileNode, Node, ValidationIssue } from '../lib/types';
  import Icon from './Icon.svelte';
  import HungerBar from './HungerBar.svelte';

  let { itemUuid }: { itemUuid: string } = $props();

  const EFFECTS: { id: string; label: string }[] = [
    { id: 'minecraft:regeneration', label: 'ترمیم بدن' },
    { id: 'minecraft:fire_resistance', label: 'مقاومت به آتش' },
    { id: 'minecraft:speed', label: 'سرعت' },
    { id: 'minecraft:strength', label: 'قدرت' },
    { id: 'minecraft:absorption', label: 'جذب آسیب' },
    { id: 'minecraft:resistance', label: 'مقاومت' },
    { id: 'minecraft:jump_boost', label: 'پرش بلندتر' },
    { id: 'minecraft:night_vision', label: 'دیدن در تاریکی' },
    { id: 'minecraft:water_breathing', label: 'نفس زیر آب' },
    { id: 'minecraft:haste', label: 'تندکاری' },
    { id: 'minecraft:luck', label: 'خوش‌شانسی' },
    { id: 'minecraft:health_boost', label: 'سلامتی بیشتر' },
    { id: 'minecraft:saturation', label: 'سیری' },
    { id: 'minecraft:glowing', label: 'درخشش' }
  ];

  const CONTAINERS: { id: string; label: string }[] = [
    { id: '', label: 'چیزی باقی نمی‌مونه' },
    { id: 'minecraft:bowl', label: 'کاسه (مثل سوپ)' },
    { id: 'minecraft:glass_bottle', label: 'بطری شیشه‌ای' },
    { id: 'minecraft:bucket', label: 'سطل' }
  ];

  const SOUNDS: { id: string; label: string }[] = [
    { id: 'generic_eat', label: 'خوردنی معمولی' },
    { id: 'generic_drink', label: 'نوشیدنی' },
    { id: 'honey_drink', label: 'عسل و معجون' }
  ];

  type FoodTagged = Extract<Node, { kind: 'food_profile' }>;

  let hungerDraft = $state(6);
  let satDraft = $state(6);
  let eatSecDraft = $state(1.6);
  let alwaysEdibleDraft = $state(false);
  let effectsDraft = $state<FoodProfileNode['effects']>([]);
  let containerDraft = $state('');
  let animationDraft = $state<'eat' | 'drink'>('eat');
  let soundDraft = $state('generic_eat');
  let particlesDraft = $state(true);
  let advancedOpen = $state(false);

  const profile = $derived.by<FoodTagged | null>(() => {
    if (!app.snapshot) return null;
    const found = Object.values(app.snapshot.project.nodes).find(
      (n): n is FoodTagged => n.kind === 'food_profile' && n.itemUuid === itemUuid
    );
    return found ?? null;
  });

  const profileIssues = $derived.by<ValidationIssue[]>(() => {
    if (!profile || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((issue) => issue.nodeUuid === profile.uuid);
  });

  const hasAdvancedIssues = $derived(
    profileIssues.some(
      (i) =>
        i.field.startsWith('effects') ||
        i.field === 'containerReturn' ||
        i.field === 'sound' ||
        i.field === 'animation' ||
        i.field === 'alwaysEdible'
    )
  );

  function syncFromProfile(p: FoodTagged | null) {
    if (!p) return;
    untrack(() => {
      hungerDraft = p.hunger;
      satDraft = p.saturation;
      eatSecDraft = Number((p.eatTicks / 20).toFixed(2));
      alwaysEdibleDraft = p.alwaysEdible;
      effectsDraft = p.effects.map((e) => ({ ...e }));
      containerDraft = p.containerReturn ?? '';
      animationDraft = p.animation;
      soundDraft = p.sound;
      particlesDraft = p.consumeParticles;
    });
  }

  $effect(() => {
    const uuid = profile?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFromProfile(profile);
  });

  function fa(n: number | string): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 1 });
  }

  function errorsFor(field: string): ValidationIssue[] {
    const out = profileIssues.filter((i) => i.field === field && i.severity === 'error');
    const local = app.errorField;
    if (local && local.field === field && !out.some((i) => i.messageFa === local.message)) {
      return [
        ...out,
        {
          code: 'command.food',
          severity: 'error',
          nodeUuid: profile?.uuid ?? null,
          path: '',
          field,
          messageFa: local.message,
          technical: '',
          fix: null
        } as ValidationIssue
      ];
    }
    return out;
  }

  function warningsFor(field: string): ValidationIssue[] {
    return profileIssues.filter((i) => i.field === field && i.severity === 'warning');
  }

  function effectErrors(index: number, key: 'effect' | 'durationTicks' | 'amplifier' | 'chance'): ValidationIssue[] {
    return profileIssues.filter(
      (i) => i.field === `effects[${index}].${key}` && i.severity === 'error'
    );
  }

  async function attach() {
    await app.runCommand({
      cmd: 'AttachFood',
      itemUuid,
      hunger: null,
      saturation: null,
      eatTicks: null
    });
  }

  async function removeFood() {
    if (!profile) return;
    const node = app.snapshot?.project.nodes[profile.uuid];
    if (!node) return;
    await app.runCommand({ cmd: 'DeleteNode', uuid: profile.uuid });
    app.notify('info', 'این آیتم دیگه غذا نیست.');
  }

  async function setField(update: unknown) {
    if (!profile) return;
    await app.runCommand({ cmd: 'SetFoodField', uuid: profile.uuid, update: update as never });
  }

  async function commitHunger(e?: Event) {
    if (!profile) return;
    const raw = e ? Number((e.currentTarget as HTMLInputElement).value) : Number(hungerDraft);
    const v = Math.max(0, Math.min(20, Math.round(Number.isFinite(raw) ? raw : 6)));
    hungerDraft = v;
    if (v !== profile.hunger) await setField({ field: 'hunger', value: v });
  }

  async function commitSat(e?: Event) {
    if (!profile) return;
    const raw = e ? Number((e.currentTarget as HTMLInputElement).value) : Number(satDraft);
    const v = Math.max(0, Math.min(20, Math.round((Number.isFinite(raw) ? raw : 6) * 2) / 2));
    satDraft = v;
    if (v !== profile.saturation) await setField({ field: 'saturation', value: v });
  }

  async function commitEat(e?: Event) {
    if (!profile) return;
    const raw = e ? Number((e.currentTarget as HTMLInputElement).value) : Number(eatSecDraft);
    const secs = Math.max(0.05, Math.min(10, Number.isFinite(raw) && raw > 0 ? raw : 1.6));
    const ticks = Math.max(1, Math.min(200, Math.round(secs * 20)));
    eatSecDraft = Number((ticks / 20).toFixed(2));
    if (ticks !== profile.eatTicks) await setField({ field: 'eatTicks', value: ticks });
  }

  async function commitEffects(next: FoodProfileNode['effects']) {
    if (!profile) return;
    effectsDraft = next.map((e) => ({ ...e }));
    await setField({ field: 'effects', value: next });
  }

  function addEffect() {
    const used = new Set(effectsDraft.map((e) => e.effect));
    const pick = EFFECTS.find((e) => !used.has(e.id))?.id ?? 'minecraft:regeneration';
    commitEffects([
      ...effectsDraft,
      { effect: pick, durationTicks: 100, amplifier: 0, chance: 1 }
    ]);
  }

  function updateEffect(index: number, patch: Partial<FoodProfileNode['effects'][number]>) {
    const next = effectsDraft.map((e, i) => (i === index ? { ...e, ...patch } : { ...e }));
    commitEffects(next);
  }

  function removeEffect(index: number) {
    commitEffects(effectsDraft.filter((_, i) => i !== index));
  }

  async function commitEffectDraftValues() {
    // Reads current draft values (numeric fields) and pushes one transaction.
    if (!profile) return;
    const next = effectsDraft.map((e) => {
      const duration = Number(e.durationTicks);
      const amp = Number(e.amplifier);
      const chance = Number(e.chance);
      return {
        effect: e.effect,
        durationTicks: Math.max(20, Math.min(72000, Math.round(Number.isFinite(duration) ? duration : 100))),
        amplifier: Math.max(0, Math.min(4, Math.round(Number.isFinite(amp) ? amp : 0))),
        chance: Math.max(0, Math.min(1, Number.isFinite(chance) ? chance : 1))
      };
    });
    await commitEffects(next);
  }
</script>

<section class="food-card" data-testid="food-section">
  <header class="food-head">
    <div class="row">
      <span class="f-ico"><Icon name="item" size={14} /></span>
      <div>
        <h3>غذا</h3>
        <p class="faint">وقتی بازیکن بخوردش، گرسنگی و سیری‌ش پر می‌شه.</p>
      </div>
    </div>
    {#if profile}
      <button class="icon-btn" onclick={removeFood} title="غذا نباشه" aria-label="حذف پروفایل غذا" data-testid="food-remove">
        <Icon name="trash" size={14} />
      </button>
    {/if}
  </header>

  {#if !profile}
    <div class="attach-box">
      <div class="attach-art" aria-hidden="true">
        <HungerBar hunger={6} saturation={6} compact />
      </div>
      <div class="grow">
        <div class="attach-title">این آیتم رو غذا کن</div>
        <div class="hint">یه پروفایل آماده می‌سازیم: ۶ دانه گرسنگی، خوردن ۱٫۶ ثانیه‌ای؛ بعدش هر چی خواستی عوض کن.</div>
      </div>
      <button class="btn primary" onclick={attach} disabled={app.busy} data-testid="food-attach">
        <Icon name="plus" size={14} />
        غذاش کن
      </button>
    </div>
  {:else}
    <div class="preview-box">
      <HungerBar hunger={hungerDraft} saturation={satDraft} />
      <p class="mini-explain">
        هر ران مرغ (۲ واحد گرسنگی) یه‌کم شکمت رو پر می‌کنه؛ سیری پنهان یه ذخیرهٔ نامرئیه که
        اول مصرف می‌شه تا دیرتر گشنه بشی. بالاتر یعنی سیرتر می‌مونی.
      </p>
    </div>

    <div class="field" class:has-error={errorsFor('hunger').length > 0}>
      <label for="food-hunger">
        چقدر سیر می‌کنه؟
        <span class="val">{fa(hungerDraft)} از ۲۰</span>
      </label>
      <input
        id="food-hunger"
        class="range"
        type="range"
        min="0"
        max="20"
        step="1"
        bind:value={hungerDraft}
        oninput={() => app.clearErrorField('hunger')}
        onchange={(e) => commitHunger(e)}
        data-testid="food-hunger" data-field="hunger"
      />
      <span class="hint">۰ تا ۲۰؛ هر ۱ واحد نصف یه ران مرغه. یه سیب ۴ و یه استیک ۸ می‌ده.</span>
      {#each errorsFor('hunger') as err}
        <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
      {/each}
      {#each warningsFor('hunger') as warn}
        <div class="field-warn"><Icon name="info" size={12} /> {warn.messageFa}</div>
      {/each}
    </div>

    <div class="field" class:has-error={errorsFor('saturation').length > 0}>
      <label for="food-saturation">
        سیری پنهان
        <span class="val">{fa(satDraft)} از ۲۰</span>
      </label>
      <input
        id="food-saturation"
        class="range"
        type="range"
        min="0"
        max="20"
        step="0.5"
        bind:value={satDraft}
        oninput={() => app.clearErrorField('saturation')}
        onchange={(e) => commitSat(e)}
        data-testid="food-saturation" data-field="saturation"
      />
      <span class="hint">معمولاً تا دو برابر گرسنگی قشنگه؛ بیشترش توی بازی هدر می‌ره.</span>
      {#each errorsFor('saturation') as err}
        <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
      {/each}
      {#each warningsFor('saturation') as warn}
        <div class="field-warn"><Icon name="info" size={12} /> {warn.messageFa}</div>
      {/each}
    </div>

    <div class="field" class:has-error={errorsFor('eatTicks').length > 0}>
      <label for="food-eat">
        چقدر طول بکشه بخوردش؟
        <span class="val">{fa(eatSecDraft)} ثانیه</span>
      </label>
      <input
        id="food-eat"
        class="range"
        type="range"
        min="0.5"
        max="6"
        step="0.1"
        bind:value={eatSecDraft}
        oninput={() => app.clearErrorField('eatTicks')}
        onchange={(e) => commitEat(e)}
        data-testid="food-eat-sec" data-field="eatTicks"
      />
      <span class="hint">خودِ ماینکرفت برای خوردن ۱٫۶ ثانیه وقت می‌ذاره؛ کمترش سریع‌تره.</span>
      {#each errorsFor('eatTicks') as err}
        <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
      {/each}
    </div>

    <button
      class="expander small-expander"
      onclick={() => (advancedOpen = !advancedOpen)}
      aria-expanded={advancedOpen}
      data-testid="food-advanced"
    >
      <Icon name="chevron" size={14} />
      تنظیمات بیشتر غذا
      {#if hasAdvancedIssues}
        <span class="pill danger">نیاز به نگاه</span>
      {/if}
    </button>

    {#if advancedOpen}
      <div class="advanced-box">
        <div class="setting-row">
          <div class="grow">
            <div class="title">همیشه قابل خوردن</div>
            <div class="desc">حتی وقتی سیر سیری هم می‌شه خوردش (مثل سیب طلایی).</div>
          </div>
          <button
            class="switch"
            role="switch"
            aria-checked={alwaysEdibleDraft}
            aria-label="همیشه قابل خوردن"
            onclick={() => {
              alwaysEdibleDraft = !alwaysEdibleDraft;
              setField({ field: 'alwaysEdible', value: alwaysEdibleDraft });
            }}
            data-field="alwaysEdible"
          ></button>
        </div>

        <div class="field">
          <label>افکت‌ها موقع خوردن</label>
          <span class="hint">هر افکت شانس و مدت خودش رو داره؛ مثلاً ۵۰٪ شانس ترمیم برای ۵ ثانیه.</span>
          {#if effectsDraft.length === 0}
            <div class="empty-effects">هنوز افکتی نداری.</div>
          {/if}
          {#each errorsFor('effects') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
          {#each effectsDraft as eff, i (i)}
            <div class="effect-card" data-testid="food-effect">
              <div class="row">
                <select
                  class="select grow"
                  value={eff.effect}
                  onchange={(e) =>
                    updateEffect(i, { effect: (e.currentTarget as HTMLSelectElement).value })}
                  data-field={`effects[${i}].effect`}
                  aria-label="نوع افکت"
                >
                  {#each EFFECTS as opt (opt.id)}
                    <option value={opt.id}>{opt.label}</option>
                  {/each}
                </select>
                <button
                  class="icon-btn"
                  onclick={() => removeEffect(i)}
                  aria-label="حذف افکت"
                  title="حذف افکت"
                >
                  <Icon name="trash" size={13} />
                </button>
              </div>
              <div class="effect-grid">
                <label class="mini-field">
                  مدت (ثانیه)
                  <input
                    class="input ltr"
                    type="number"
                    min="1"
                    max="3600"
                    value={Math.round(eff.durationTicks / 20)}
                    onchange={(e) =>
                      updateEffect(i, {
                        durationTicks: Math.max(
                          20,
                          Math.min(72000, Math.round(Number((e.currentTarget as HTMLInputElement).value) * 20))
                        )
                      })}
                    data-field={`effects[${i}].durationTicks`}
                  />
                </label>
                <label class="mini-field">
                  سطح
                  <select
                    class="select"
                    value={eff.amplifier}
                    onchange={(e) =>
                      updateEffect(i, {
                        amplifier: Number((e.currentTarget as HTMLSelectElement).value)
                      })}
                    data-field={`effects[${i}].amplifier`}
                  >
                    <option value="0">I</option>
                    <option value="1">II</option>
                    <option value="2">III</option>
                    <option value="3">IV</option>
                    <option value="4">V</option>
                  </select>
                </label>
                <label class="mini-field">
                  شانس (٪)
                  <input
                    class="input ltr"
                    type="number"
                    min="0"
                    max="100"
                    step="5"
                    value={Math.round(eff.chance * 100)}
                    onchange={(e) =>
                      updateEffect(i, {
                        chance: Math.max(
                          0,
                          Math.min(1, Number((e.currentTarget as HTMLInputElement).value) / 100)
                        )
                      })}
                    data-field={`effects[${i}].chance`}
                  />
                </label>
              </div>
              {#each effectErrors(i, 'effect') as err}
                <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
              {/each}
              {#each effectErrors(i, 'durationTicks') as err}
                <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
              {/each}
              {#each effectErrors(i, 'amplifier') as err}
                <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
              {/each}
              {#each effectErrors(i, 'chance') as err}
                <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
              {/each}
            </div>
          {/each}
          <div class="row wrap">
            <button class="btn small" onclick={addEffect} disabled={app.busy} data-testid="food-add-effect">
              <Icon name="plus" size={13} /> افکت جدید
            </button>
            {#if profileIssues.some((i) => i.field.startsWith('effects'))}
              <button class="btn small" onclick={commitEffectDraftValues}>
                <Icon name="check" size={13} /> اعمال تغییرها
              </button>
            {/if}
          </div>
        </div>

        <div class="field" class:has-error={errorsFor('containerReturn').length > 0}>
          <label for="food-container">بعد از خوردن چی باقی می‌مونه؟</label>
          <select
            id="food-container"
            class="select"
            value={containerDraft}
            onchange={(e) => {
              containerDraft = (e.currentTarget as HTMLSelectElement).value;
              setField({ field: 'containerReturn', value: containerDraft ? containerDraft : null });
            }}
            data-testid="food-container" data-field="containerReturn"
          >
            {#each CONTAINERS as c (c.id)}
              <option value={c.id}>{c.label}</option>
            {/each}
          </select>
          {#each errorsFor('containerReturn') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
        </div>

        <div class="two-col">
          <div class="field">
            <label for="food-animation">حرکت خوردن</label>
            <select
              id="food-animation"
              class="select"
              value={animationDraft}
              onchange={(e) => {
                animationDraft = (e.currentTarget as HTMLSelectElement).value as 'eat' | 'drink';
                setField({ field: 'animation', value: animationDraft });
              }}
              data-testid="food-animation" data-field="animation"
            >
              <option value="eat">خوردن (لقمه)</option>
              <option value="drink">نوشیدن (معجون)</option>
            </select>
          </div>
          <div class="field">
            <label for="food-sound">صدای خوردن</label>
            <select
              id="food-sound"
              class="select"
              value={soundDraft}
              onchange={(e) => {
                soundDraft = (e.currentTarget as HTMLSelectElement).value;
                setField({ field: 'sound', value: soundDraft });
              }}
              data-testid="food-sound" data-field="sound"
            >
              {#each SOUNDS as s (s.id)}
                <option value={s.id}>{s.label}</option>
              {/each}
            </select>
            {#each errorsFor('sound') as err}
              <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
            {/each}
          </div>
        </div>

        <div class="setting-row">
          <div class="grow">
            <div class="title">ذره‌های ریز خوردن</div>
            <div class="desc">موقع جویدن چند تا خردهٔ کوچیک پخش می‌شه.</div>
          </div>
          <button
            class="switch"
            role="switch"
            aria-checked={particlesDraft}
            aria-label="ذره‌های خوردن"
            onclick={() => {
              particlesDraft = !particlesDraft;
              setField({ field: 'consumeParticles', value: particlesDraft });
            }}
          ></button>
        </div>
      </div>
    {/if}
  {/if}
</section>

<style>
  .food-card {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(232, 132, 60, 0.28);
    background: linear-gradient(180deg, rgba(232, 132, 60, 0.075), rgba(232, 132, 60, 0.015));
  }
  .food-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 6px;
  }
  .food-head h3 {
    margin: 0;
    font-size: 12px;
  }
  .food-head p {
    margin: 0;
    font-size: 10px;
    line-height: 1.5;
  }
  .f-ico {
    width: 27px;
    height: 27px;
    display: grid;
    place-items: center;
    border-radius: 8px;
    color: #ffbe6a;
    background: rgba(232, 132, 60, 0.16);
    border: 1px solid rgba(232, 132, 60, 0.28);
    flex: 0 0 auto;
  }
  .attach-box {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    padding: 8px;
    border-radius: 10px;
    border: 1px dashed rgba(232, 132, 60, 0.35);
    background: rgba(0, 0, 0, 0.16);
  }
  .attach-art {
    width: 48px;
    flex: 0 0 auto;
    padding: 4px;
    border-radius: 8px;
    background: rgba(0, 0, 0, 0.22);
    border: 1px solid var(--border);
    overflow: hidden;
  }
  .attach-title {
    font-size: 11.5px;
    font-weight: 600;
  }
  .preview-box {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.2);
  }
  .mini-explain {
    margin: 0;
    font-size: 10px;
    line-height: 1.65;
    color: var(--faint);
  }
  .field label {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  .val {
    color: var(--accent);
    font-size: 10.5px;
    font-weight: 600;
    white-space: nowrap;
  }
  .range {
    width: 100%;
    accent-color: #e8843c;
    height: 18px;
    cursor: pointer;
  }
  .small-expander {
    min-height: 28px;
    font-size: 11px;
  }
  .advanced-box {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 9px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.16);
  }
  .effect-card {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 7px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .effect-grid {
    display: grid;
    grid-template-columns: 1fr 0.75fr 0.85fr;
    gap: 5px;
  }
  .mini-field {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 9.5px;
    color: var(--muted);
    min-width: 0;
  }
  .empty-effects {
    font-size: 10.5px;
    color: var(--faint);
    padding: 5px 0;
  }
  .two-col {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 7px;
  }
  .setting-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .setting-row .title {
    font-size: 11.5px;
    font-weight: 600;
  }
  .setting-row .desc {
    font-size: 10px;
    color: var(--faint);
    line-height: 1.5;
  }
</style>
