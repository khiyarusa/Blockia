<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type { ApiChange, MigrationPlan, TargetPins } from '../lib/types';
  import Icon from './Icon.svelte';

  let working = $state<'apply' | 'restore' | null>(null);
  let lastMessage = $state('');
  let lastOk = $state<boolean | null>(null);
  let shownPlan = $state<MigrationPlan | null>(null);
  let backupPath = $state<string | null>(null);

  const livePlan = $derived(app.snapshot?.migrationPlan ?? null);
  const plan = $derived(livePlan && (livePlan.canApply || livePlan.needsRetarget || livePlan.needsSchemaMigration) ? livePlan : shownPlan ?? livePlan);
  const changes = $derived<ApiChange[]>(plan?.breakingChanges ?? []);
  const pinRows: { key: keyof TargetPins; label: string }[] = [
    { key: 'minecraft', label: 'ماینکرفت' },
    { key: 'loader', label: 'Fabric Loader' },
    { key: 'fabricApi', label: 'Fabric API' },
    { key: 'loom', label: 'Loom' },
    { key: 'gradle', label: 'Gradle' },
    { key: 'java', label: 'جاوا' }
  ];

  async function applyMigration() {
    if (working || !app.snapshot) return;
    working = 'apply';
    lastMessage = '';
    try {
      const res = await api.migrationApply({ backup: true });
      app.handleFocus(res.snapshot);
      shownPlan = res.plan;
      backupPath = res.backupPath;
      lastOk = res.ok;
      lastMessage = res.messageFa;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      lastMessage = 'مهاجرت انجام نشد؛ دوباره امتحان کن.';
      app.notify('error', lastMessage, String(err));
    } finally {
      working = null;
    }
  }

  async function restoreBackup() {
    if (working || !app.snapshot) return;
    working = 'restore';
    lastMessage = '';
    try {
      const res = await api.migrationRestore();
      app.handleFocus(res.snapshot);
      shownPlan = res.plan;
      backupPath = res.backupPath;
      lastOk = res.ok;
      lastMessage = res.messageFa;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      lastMessage = 'برگرداندن پشتیبان انجام نشد؛ دوباره امتحان کن.';
      app.notify('error', lastMessage, String(err));
    } finally {
      working = null;
    }
  }

  function pinValue(pins: TargetPins | undefined, key: keyof TargetPins): string {
    if (!pins) return '';
    return String(pins[key]);
  }
</script>

<div class="panel-body" data-testid="migration-section">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="refresh" size={18} /></span>
      <div class="grow">
        <h3>مهاجرت نسخه و هدف خروجی</h3>
        <p class="hint">
          پروژه‌های قدیمی با هدف قدیمی باز می‌شن و خودکار عوض نمی‌شن. اینجا می‌بینی چه چیزهایی عوض می‌شه، اول پشتیبان ذخیره
          می‌شه و بعد هدف پروژه با یه فرمان قابل برگشت به هدف قفل‌شدهٔ فعلی می‌ره.
        </p>
      </div>
    </div>
    {#if plan}
      <div class="pills" data-testid="migration-status-pills">
        <span class="pill ltr mono">IR v{plan.schemaVersion} → v{plan.targetSchemaVersion}</span>
        <span class="pill">{plan.presentKindCount.toLocaleString('fa-IR')} نوع شیء</span>
        {#if plan.needsRetarget}
          <span class="pill warn" data-testid="migration-needed">هدف قدیمیه — مهاجرت لازمه</span>
        {:else}
          <span class="pill ok" data-testid="migration-current">روی هدف فعلیه</span>
        {/if}
        {#if plan.backupRequired}
          <span class="pill">پشتیبان قبل از تغییر: {plan.backupFileName}</span>
        {/if}
      </div>
      <p class="summary" data-testid="migration-summary">{plan.summaryFa}</p>
    {/if}
  </section>

  {#if plan}
    <section class="card" data-testid="migration-pins">
      <div class="section-title">هدف قدیمی در برابر هدف فعلی</div>
      <div class="pin-table">
        <div class="pin-head"><span>مؤلفه</span><span>الان</span><span>هدف جدید</span></div>
        {#each pinRows as row (row.key)}
          {@const changed = pinValue(plan.from, row.key) !== pinValue(plan.to, row.key)}
          <div class="pin-row" class:changed data-testid={`migration-pin-${row.key}`}>
            <span>{row.label}</span>
            <span class="ltr mono old">{pinValue(plan.from, row.key)}</span>
            <span class="ltr mono new">{pinValue(plan.to, row.key)}</span>
          </div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="migration-changes">
      <div class="section-title">تغییرهایی که باید بدونی</div>
      {#if changes.length === 0}
        <p class="hint">هیچ تغییر شکسته‌ای برای این پروژه لازم نیست.</p>
      {:else}
        <div class="change-list">
          {#each changes as change (change.id)}
            <div class="change-row" data-testid={`migration-change-${change.id}`}>
              <div class="row between">
                <strong>{change.titleFa}</strong>
                <div class="row">
                  <span class="pill" class:danger={change.severity === 'breaking'}>{change.severity === 'breaking' ? 'شکستن سازگاری' : 'هشدار'}</span>
                  <span class="pill" class:ok={change.autoHandled}>{change.autoHandled ? 'خودکار' : 'بازبینی دستی'}</span>
                </div>
              </div>
              <p class="hint">{change.detailFa}</p>
            </div>
          {/each}
        </div>
      {/if}
      <div class="backup-note" data-testid="migration-backup-note">
        <Icon name="shield" size={13} />
        قبل از هر تغییری نسخهٔ پشتیبان کامل پروژه در فایل {plan.backupFileName} کنار پوشهٔ پروژه ذخیره می‌شه؛ بعداً با یه کلیک برمی‌گرده.
      </div>
      {#if backupPath}
        <div class="ltr mono backup-path" data-testid="migration-backup-path">{backupPath}</div>
      {/if}
      <div class="row wrap">
        <button
          class="btn primary small"
          onclick={applyMigration}
          disabled={working !== null || !plan.canApply}
          data-testid="migration-apply"
        >
          {#if working === 'apply'}<span class="spin tiny"></span>{:else}<Icon name="refresh" size={13} />{/if}
          مهاجرت به هدف فعلی (با پشتیبان)
        </button>
        <button
          class="btn small"
          onclick={restoreBackup}
          disabled={working !== null}
          data-testid="migration-restore"
        >
          {#if working === 'restore'}<span class="spin tiny"></span>{:else}<Icon name="undo" size={13} />{/if}
          برگرداندن نسخهٔ پشتیبان
        </button>
        <button class="btn small" onclick={() => app.open('export')} data-testid="migration-go-export">
          <Icon name="export" size={13} /> برو به خروجی و تست سرور
        </button>
      </div>
      {#if lastMessage}
        <p class="result" class:err={lastOk === false} data-testid="migration-message">{lastMessage}</p>
      {/if}
    </section>

    <section class="card" data-testid="migration-after">
      <div class="section-title">بعد از مهاجرت چه کار کنم؟</div>
      <ol class="steps">
        <li>هدف پروژه به ماینکرفت 26.4.1 و Java 25 منتقل شد و پشتیبان گرفته شد.</li>
        <li>توی صفحهٔ «خروجی مود» سورس‌ها و jar تازه رو بساز؛ فایل‌های data/ دوباره با اسکیمای 26.4.1 نوشته می‌شن.</li>
        <li>دکمهٔ تست سرور واقعی رو بزن تا مطمئن شی شناسه‌ها و دستور ساخت روی سرور Fabric بالا می‌آن.</li>
        <li>اگه بعدش نظرت عوض شد، همین‌جا «برگرداندن نسخهٔ پشتیبان» هدف و محتوای قبلی رو برمی‌گردونه.</li>
      </ol>
      <p class="hint">
        موتور مهاجرت فایل پروژه v0 رو هم می‌شناسه و به v{plan.targetSchemaVersion} می‌رسونه؛ نسخه‌های ناشناخته با خطای فارسی باز می‌شن، نه
        با حدس زدن.
      </p>
    </section>
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 9px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(255,190,110,0.16); color: #ffcf8a; flex: 0 0 auto; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 11px; line-height: 1.75; color: var(--muted); }
  .summary { margin: 0; font-size: 11px; line-height: 1.75; color: var(--text-soft, var(--text)); }
  .pills { display: flex; flex-wrap: wrap; gap: 5px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 10px; white-space: nowrap; }
  .pill.ok { border-color: rgba(95,220,140,0.4); color: #8ff0b4; }
  .pill.warn { border-color: rgba(255,198,109,0.4); color: #ffc98a; }
  .pill.danger { border-color: rgba(255,130,110,0.45); color: #ffb0a0; }
  .pin-table { display: flex; flex-direction: column; gap: 4px; }
  .pin-head, .pin-row { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 6px; padding: 5px 7px; border-radius: 8px; font-size: 10.5px; align-items: center; }
  .pin-head { color: var(--muted); font-size: 9.5px; padding-bottom: 0; }
  .pin-row { background: rgba(0,0,0,0.16); border: 1px solid rgba(255,255,255,0.06); }
  .pin-row.changed { border-color: rgba(255,198,109,0.32); }
  .pin-row .old { color: #ffb0a0; }
  .pin-row .new { color: #8ff0b4; }
  .change-list { display: flex; flex-direction: column; gap: 6px; }
  .change-row { display: flex; flex-direction: column; gap: 4px; padding: 7px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(0,0,0,0.16); }
  .change-row strong { font-size: 11px; }
  .row { display: flex; align-items: center; gap: 5px; flex-wrap: wrap; }
  .row.between { justify-content: space-between; }
  .backup-note { display: flex; align-items: center; gap: 6px; padding: 7px; border-radius: 9px; border: 1px solid rgba(110,200,255,0.28); background: rgba(110,200,255,0.06); color: #b9e0ff; font-size: 10.5px; line-height: 1.65; }
  .backup-path { font-size: 9px; color: var(--muted); direction: ltr; text-align: left; overflow-wrap: anywhere; }
  .small { font-size: 10.5px; }
  .result { margin: 0; font-size: 11px; line-height: 1.7; color: #8ff0b4; }
  .result.err { color: #ffb0a0; }
  .steps { margin: 0; padding-right: 18px; display: flex; flex-direction: column; gap: 4px; font-size: 11px; line-height: 1.75; color: var(--muted); }
  .section-title { font-size: 12px; font-weight: 700; }
  .btn.primary { }
  @media (max-width: 1100px) { .pin-head, .pin-row { grid-template-columns: 1fr 1fr 1fr; } }
</style>
