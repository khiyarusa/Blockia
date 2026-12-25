<script lang="ts">
  import { app } from '../lib/state.svelte';
  import type { HistoryItem } from '../lib/types';
  import Icon from './Icon.svelte';

  function actorIcon(item: HistoryItem): string {
    return item.actorIcon || 'user';
  }

  function actorLabel(item: HistoryItem): string {
    return item.actorLabelFa || 'تو';
  }

  function faNum(n: number): string {
    return n.toLocaleString('fa-IR');
  }
</script>

<div class="panel-body">
  <div class="row">
    <button class="btn" disabled={!app.snapshot?.canUndo || app.busy} onclick={() => app.undo()}>
      <Icon name="undo" size={15} />
      برگرد
    </button>
    <button class="btn" disabled={!app.snapshot?.canRedo || app.busy} onclick={() => app.redo()}>
      <Icon name="redo" size={15} />
      دوباره
    </button>
    <span class="grow"></span>
    <span class="pill">
      {faNum(app.snapshot?.history.length ?? 0)} کار
    </span>
  </div>

  <p class="hint">
    هر کاری که انجام بدی اینجا ثبت می‌شه. کارهای دستیار هم یک‌جا برمی‌گردن.
  </p>

  {#if app.snapshot && app.snapshot.redo.length > 0}
    <div class="branch">
      <div class="branch-title">
        <Icon name="redo" size={12} />
        شاخهٔ دوباره‌کاری
      </div>
      {#each [...app.snapshot.redo].reverse() as item (item.id)}
        <div class="entry dim">
          <span class="dot"></span>
          <div class="grow">
            <div class="label ellipsis">{item.labelFa}</div>
            <div class="sub">{actorLabel(item)} · مرحلهٔ {faNum(item.seq)}</div>
          </div>
        </div>
      {/each}
    </div>
  {/if}

  <div class="timeline">
    {#each [...(app.snapshot?.history ?? [])].reverse() as item (item.id)}
      <div class="entry" class:agent={item.actor === 'agent'} data-testid={`history-${item.seq}`}>
        <span class="dot" class:agent={item.actor === 'agent'}></span>
        <div class="grow">
          <div class="label">{item.labelFa}</div>
          <div class="sub">
            <span class="who">
              <Icon name={actorIcon(item)} size={11} />
              {actorLabel(item)}
            </span>
            <span>·</span>
            <span>{item.stepCount > 1 ? `${faNum(item.stepCount)} کار با هم` : 'یک کار'}</span>
            <span class="ltr mono faint">#{item.seq}</span>
          </div>
        </div>
        {#if item.actor === 'agent'}
          <span class="pill accent">دستیار</span>
        {/if}
      </div>
    {/each}
    {#if app.snapshot && app.snapshot.history.length === 0}
      <div class="empty">
        <Icon name="history" size={24} />
        <p>هنوز کاری انجام ندادی. یه چیزی رو عوض کن تا اینجا بیاد.</p>
      </div>
    {/if}
  </div>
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
  .hint {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
    line-height: 1.6;
  }
  .branch {
    border: 1px dashed var(--border);
    border-radius: 10px;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    background: rgba(255, 255, 255, 0.015);
  }
  .branch-title {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 10.5px;
    color: var(--faint);
  }
  .timeline {
    overflow-y: auto;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 2px 2px 8px;
  }
  .entry {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
    position: relative;
  }
  .entry.agent {
    border-color: rgba(255, 180, 84, 0.32);
    background: linear-gradient(90deg, rgba(120, 200, 255, 0.08), rgba(255, 180, 84, 0.09));
  }
  .entry.dim {
    opacity: 0.55;
  }
  .dot {
    width: 7px;
    height: 7px;
    margin-top: 6px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
    flex: 0 0 auto;
  }
  .dot.agent {
    background: #8fd0ff;
    box-shadow: 0 0 0 3px rgba(143, 208, 255, 0.18);
  }
  .label {
    font-size: 12px;
    color: var(--text);
    line-height: 1.55;
    overflow-wrap: anywhere;
  }
  .sub {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    color: var(--faint);
    font-size: 10.5px;
    margin-top: 2px;
  }
  .who {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    color: var(--muted);
  }
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 28px 14px;
    color: var(--muted);
    text-align: center;
  }
  .empty p {
    margin: 0;
    font-size: 12px;
    max-width: 220px;
  }
</style>
