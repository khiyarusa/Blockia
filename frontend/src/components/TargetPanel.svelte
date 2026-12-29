<script lang="ts">
  import { app } from '../lib/state.svelte';
  import Icon from './Icon.svelte';

  const matrix = $derived(app.snapshot?.targetMatrix ?? null);
  const rows = $derived(matrix?.rows ?? []);
  const unsupported = $derived(rows.filter((r) => !r.neoforgeSupported));
  const sharedData = $derived(rows.filter((r) => r.sharedData).length);
  const sharedAssets = $derived(rows.filter((r) => r.sharedAssets).length);
  const loaderJava = $derived(rows.filter((r) => r.loaderJava).length);

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }
</script>

<div class="panel-body" data-testid="target-section">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="target" size={18} /></span>
      <div class="grow">
        <h3>سازگاری لودرها و ماتریس قابلیت</h3>
        <p class="hint">
          {matrix?.summaryFa ?? 'داده‌ها و بافت‌ها مستقل از لودر ساخته می‌شن و کد جاوا برای هر لودر جدا نگه داشته می‌شه.'}
        </p>
      </div>
    </div>
    {#if matrix}
      <div class="loader-grid" data-testid="target-loaders">
        <button class="loader-card active" data-testid="loader-fabric" aria-pressed="true">
          <span class="loader-top"><Icon name="check" size={13} /> Fabric</span>
          <strong>{matrix.activeLabelFa}</strong>
          <small class="ltr mono">MC {matrix.minecraft} · Loader {matrix.fabricLoader} · API {matrix.fabricApi}</small>
          <small class="ltr mono">Loom {matrix.loom} · Gradle {matrix.gradle} · Java {matrix.java}</small>
        </button>
        <button
          class="loader-card"
          class:active={matrix.neoforgeGatePassed && matrix.projectReadyForNeoforge}
          class:pending={!matrix.neoforgeGatePassed || !matrix.projectReadyForNeoforge}
          disabled={!matrix.neoforgeGatePassed || !matrix.projectReadyForNeoforge}
          data-testid="loader-neoforge"
          onclick={() => app.open('export')}
        >
          <span class="loader-top"><Icon name={matrix.neoforgeGatePassed ? 'check' : 'warning'} size={13} /> NeoForge</span>
          <strong>
            {matrix.neoforgeGatePassed
              ? matrix.projectReadyForNeoforge
                ? 'فعال — پاریتی تست‌شده'
                : 'فعال برای نوع‌های پاریتی‌شده'
              : 'به‌زودی — هنوز باز نشده'}
          </strong>
          <small>{matrix.neoforgeGateNoteFa}</small>
          <small data-testid="loader-neoforge-supported">نوع‌های فعال: {matrix.neoforgeSupportedKinds.join('، ') || 'هیچ'}</small>
          {#if matrix.neoforgeGatePassed && !matrix.projectReadyForNeoforge}
            <small>این پروژه هنوز این نوع‌ها رو داره: {matrix.projectUnsupportedKinds.join('، ')}</small>
          {/if}
        </button>
      </div>
      <div class="pills" data-testid="target-summary">
        <span class="pill ok">{fa(rows.length)} نوع شیء در ماتریس</span>
        <span class="pill">دادهٔ مشترک: {fa(sharedData)}</span>
        <span class="pill">بافت/فایل مشترک: {fa(sharedAssets)}</span>
        <span class="pill">کد مخصوص لودر: {fa(loaderJava)}</span>
        <span class="pill danger">{fa(unsupported.length)} مورد هنوز روی NeoForge نیست</span>
      </div>
    {/if}
  </section>

  {#if matrix}
    <section class="card" data-testid="target-matrix">
      <div class="section-title">هر نوع شیء کجا ساخته می‌شه؟</div>
      <div class="matrix-head">
        <span>نوع</span><span>دادهٔ مشترک</span><span>بافت/فایل</span><span>کد لودر</span><span>Fabric</span><span>NeoForge</span>
      </div>
      <div class="matrix-list">
        {#each rows as row (row.kind)}
          <div class="matrix-row" data-testid={`loader-row-${row.kind}`} data-neoforge={row.neoforgeSupported ? 'true' : 'false'}>
            <div class="kind-cell">
              <strong>{row.labelFa}</strong>
              <small class="ltr mono">{row.kind}</small>
              {#if row.unsupportedNoteFa}
                <em class="note" data-testid={`loader-unsupported-${row.kind}`}>{row.unsupportedNoteFa}</em>
              {/if}
            </div>
            <span class:yes={row.sharedData} class:no={!row.sharedData}>{row.sharedData ? 'دارد' : 'ندارد'}</span>
            <span class:yes={row.sharedAssets} class:no={!row.sharedAssets}>{row.sharedAssets ? 'دارد' : 'ندارد'}</span>
            <span class:yes={row.loaderJava} class:no={!row.loaderJava}>{row.loaderJava ? 'لازمه' : 'لازم نیست'}</span>
            <span class="badge ok">{row.fabricSupported ? 'پشتیبانی کامل' : 'ندارد'}</span>
            <span class="badge" class:warn={!row.neoforgeSupported} class:ok={row.neoforgeSupported}>{row.neoforgeStatusFa}</span>
          </div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="target-unsupported">
      <div class="section-title">هنوز روی NeoForge پشتیبانی نمی‌شن</div>
      <p class="hint">
        تا وقتی دروازهٔ پاریتی رد نشه، این‌ها فقط با Fabric خروجی می‌گیرن و در رابط با برچسب «به‌زودی» مشخص‌ن؛ هیچ jar نیمه‌کاره‌ای ساخته نمی‌شه.
      </p>
      <div class="chip-wrap" data-testid="loader-unsupported-list">
        {#each unsupported as row (row.kind)}
          <span class="chip-unsupported" title={row.summaryFa}>{row.labelFa}</span>
        {/each}
      </div>
      <p class="summary" data-testid="target-shared-note">{matrix.summaryFa}</p>
    </section>
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 9px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(140,190,255,0.14); color: #a9d1ff; flex: 0 0 auto; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 11px; line-height: 1.75; color: var(--muted); }
  .summary { margin: 0; font-size: 11px; line-height: 1.75; color: var(--muted); }
  .loader-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .loader-card { display: flex; flex-direction: column; gap: 3px; align-items: flex-start; text-align: right; padding: 9px; border-radius: 11px; border: 1px solid var(--border); background: rgba(0,0,0,0.18); color: var(--text); font-family: inherit; }
  .loader-card small { font-size: 9.5px; color: var(--muted); line-height: 1.55; }
  .loader-card.active { border-color: rgba(110,224,170,0.5); background: rgba(110,224,170,0.07); }
  .loader-card.pending { opacity: 0.85; border-color: rgba(255,198,109,0.4); background: rgba(255,198,109,0.06); cursor: not-allowed; }
  .loader-top { display: flex; align-items: center; gap: 5px; font-size: 11px; font-weight: 700; }
  .pills { display: flex; flex-wrap: wrap; gap: 5px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 10px; white-space: nowrap; }
  .pill.ok { border-color: rgba(95,220,140,0.4); color: #8ff0b4; }
  .pill.danger { border-color: rgba(255,150,110,0.4); color: #ffbe9e; }
  .matrix-head, .matrix-row { display: grid; grid-template-columns: 2.4fr 0.7fr 0.7fr 0.8fr 1fr 1.35fr; gap: 5px; align-items: start; }
  .matrix-head { font-size: 9.5px; color: var(--muted); padding: 0 4px; }
  .matrix-list { display: flex; flex-direction: column; gap: 5px; }
  .matrix-row { padding: 6px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.07); background: rgba(0,0,0,0.16); font-size: 9.5px; }
  .kind-cell { display: flex; flex-direction: column; gap: 1px; min-width: 0; }
  .kind-cell strong { font-size: 10.5px; }
  .kind-cell small { color: var(--muted); font-size: 8.5px; }
  .note { font-style: normal; font-size: 8.5px; color: #ffc98a; line-height: 1.55; margin-top: 2px; }
  .matrix-row > span { text-align: center; font-size: 9px; padding-top: 2px; }
  .yes { color: #98e8b4; }
  .no { color: var(--muted); }
  .badge { padding: 2px 5px; border-radius: 7px; border: 1px solid var(--border); line-height: 1.45; }
  .badge.ok { border-color: rgba(95,220,140,0.4); color: #8ff0b4; }
  .badge.warn { border-color: rgba(255,198,109,0.4); color: #ffc98a; }
  .chip-wrap { display: flex; flex-wrap: wrap; gap: 4px; }
  .chip-unsupported { padding: 3px 7px; border-radius: 8px; border: 1px solid rgba(255,198,109,0.32); background: rgba(255,198,109,0.06); color: #ffc98a; font-size: 9.5px; }
  .section-title { font-size: 12px; font-weight: 700; }
  @media (max-width: 1100px) { .loader-grid { grid-template-columns: 1fr; } .matrix-head, .matrix-row { grid-template-columns: 2fr 0.65fr 0.65fr 0.75fr 0.9fr 1.2fr; } }
</style>
