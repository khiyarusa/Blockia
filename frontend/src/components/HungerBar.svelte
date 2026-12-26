<script lang="ts">
  interface Props {
    hunger: number;
    saturation: number;
    compact?: boolean;
  }
  let { hunger, saturation, compact = false }: Props = $props();

  const clampedHunger = $derived(Math.max(0, Math.min(20, Number(hunger) || 0)));
  const clampedSat = $derived(Math.max(0, Math.min(20, Number(saturation) || 0)));
  const icons = $derived(
    Array.from({ length: 10 }, (_, i) => {
      const points = clampedHunger - i * 2;
      return points >= 2 ? 'full' : points === 1 ? 'half' : 'empty';
    })
  );
  function fa(n: number): string {
    return Number(n.toFixed(1)).toLocaleString('fa-IR');
  }
</script>

<div class="hunger-wrap" class:compact data-testid="hunger-bar" aria-label={`گرسنگی ${fa(clampedHunger)} از ۲۰ و سیری پنهان ${fa(clampedSat)} از ۲۰`}>
  <div class="drumsticks" role="img" aria-label={`${fa(clampedHunger)} از ۲۰ واحد گرسنگی`}>
    {#each icons as state, i (i)}
      <svg viewBox="0 0 14 14" width={compact ? 14 : 18} height={compact ? 14 : 18} class="drum {state}" aria-hidden="true">
        <path
          class="meat"
          d="M5.2 5.1c1.2-1.6 3.5-2 5.1-.9 1.8 1.2 2 3.6.7 5.2-1 1.2-2.6 1.4-3.8 2.1l-1.2.7-1.6-1 1-1c-.7-.9-.9-2.1-.2-3.1Z"
        />
        <path class="bone" d="M4.6 7.4 2.2 9.8M2 8.3l1.5 1.5" />
        <circle class="cap" cx="2" cy="10.4" r="1" />
      </svg>
    {/each}
  </div>
  {#if !compact}
    <div class="hunger-row">
      <span class="lbl">گرسنگی</span>
      <b>{fa(clampedHunger)} از ۲۰</b>
    </div>
  {/if}
  <div class="sat-line">
    {#if !compact}<span class="lbl">سیری پنهان</span>{/if}
    <div class="sat-track" role="progressbar" aria-valuemin="0" aria-valuemax="20" aria-valuenow={clampedSat} aria-label="سیری پنهان">
      <span class="sat-fill" style:width={`${(clampedSat / 20) * 100}%`}></span>
    </div>
    {#if !compact}<b>{fa(clampedSat)} از ۲۰</b>{/if}
  </div>
</div>

<style>
  .hunger-wrap {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }
  .hunger-wrap.compact {
    gap: 4px;
  }
  .drumsticks {
    display: flex;
    gap: 1px;
    direction: ltr;
    justify-content: flex-end;
  }
  .drum {
    flex: 0 0 auto;
    overflow: visible;
  }
  .drum .meat {
    fill: rgba(160, 185, 214, 0.12);
    stroke: rgba(160, 185, 214, 0.32);
    stroke-width: 0.7;
  }
  .drum .bone {
    stroke: rgba(160, 185, 214, 0.35);
    stroke-width: 1.1;
    fill: none;
    stroke-linecap: round;
  }
  .drum .cap {
    fill: rgba(160, 185, 214, 0.35);
  }
  .drum.full .meat {
    fill: #e8843c;
    stroke: #ffbe6a;
  }
  .drum.full .bone {
    stroke: #f4e3c8;
  }
  .drum.full .cap {
    fill: #f4e3c8;
  }
  .drum.half .meat {
    fill: rgba(232, 132, 60, 0.55);
    stroke: rgba(255, 190, 106, 0.7);
  }
  .drum.half .bone {
    stroke: rgba(244, 227, 200, 0.7);
  }
  .drum.half .cap {
    fill: rgba(244, 227, 200, 0.7);
  }
  .hunger-row,
  .sat-line {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .lbl {
    font-size: 10px;
    color: var(--muted);
    white-space: nowrap;
  }
  b {
    font-size: 10px;
    color: var(--text-soft);
    white-space: nowrap;
  }
  .sat-track {
    flex: 1 1 auto;
    height: 7px;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid var(--border);
    overflow: hidden;
    min-width: 34px;
  }
  .sat-fill {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: linear-gradient(90deg, #ffd166, #ffb454);
    box-shadow: 0 0 8px rgba(255, 209, 102, 0.45);
    transition: width 180ms var(--ease);
  }
  .compact .sat-track {
    height: 5px;
  }
</style>
