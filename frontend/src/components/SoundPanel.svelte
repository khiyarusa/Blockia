<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    MobNode,
    Node,
    Provenance,
    SoundCategory,
    SoundFieldUpdate,
    SoundNode,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  const CATEGORIES: { id: SoundCategory; label: string; hint: string }[] = [
    { id: 'master', label: 'کلی (Master)', hint: 'زیر کنترل صدای اصلی بازی.' },
    { id: 'music', label: 'موسیقی (Music)', hint: 'موسیقی پس‌زمینه یا منو.' },
    { id: 'record', label: 'گرامافون/دیسک (Record)', hint: 'برای دیسک موسیقی و گرامافون.' },
    { id: 'weather', label: 'آب‌وهوا (Weather)', hint: 'باران، رعد و برق و طوفان.' },
    { id: 'block', label: 'بلوک‌ها (Block)', hint: 'شکستن، گذاشتن و راه رفتن روی بلوک.' },
    { id: 'hostile', label: 'موجودهای خطرناک (Hostile)', hint: 'صدای زامبی، اسکلت و هیولاها.' },
    { id: 'neutral', label: 'موجودهای آرام (Neutral)', hint: 'حیوان‌ها و موجودهای بی‌آزار.' },
    { id: 'player', label: 'بازیکن (Player)', hint: 'قدم‌ها، آسیب و کارهای بازیکن.' },
    { id: 'ambient', label: 'محیطی (Ambient)', hint: 'صدای پس‌زمینه و محیط.' },
    { id: 'voice', label: 'صدا/گفتار (Voice)', hint: 'روایت و صداهای گفتاری.' }
  ];
  const LICENSES = ['CC0-1.0', 'CC-BY-4.0', 'MIT', 'User-owned'];

  let creating = $state(false);
  let newLicense = $state('CC0-1.0');
  let newAuthor = $state('سازندهٔ مود');
  let importBusy = $state(false);
  let importError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let categoryDraft = $state<SoundCategory>('master');
  let subtitleFaDraft = $state('');
  let subtitleEnDraft = $state('');
  let volumeDraft = $state(1);
  let pitchDraft = $state(1);
  let musicDiscDraft = $state(false);
  let discComparatorDraft = $state(11);
  let wireBlockDraft = $state('');
  let trimStartDraft = $state(0);
  let trimEndDraft = $state(0);
  let fadeInDraft = $state(0);
  let fadeOutDraft = $state(0);
  let provLicense = $state('CC0-1.0');
  let provAuthor = $state('');
  let provNote = $state('');

  let playing = $state(false);
  let playCount = $state(0);
  let playheadMs = $state(0);
  let playMode = $state('');
  let decodedPeaks = $state<number[]>([]);
  let decodedKey = '';
  let decodedBuffer: AudioBuffer | null = null;
  let audioCtx: AudioContext | null = null;
  let activeSource: AudioBufferSourceNode | null = null;
  let activeGain: GainNode | null = null;
  let htmlAudio: HTMLAudioElement | null = null;
  let playTimer: ReturnType<typeof setInterval> | null = null;

  const sounds = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'sound' }> => n.kind === 'sound')
  );
  const fx = $derived.by<SoundNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'sound') return sel;
    return sounds[0] ?? null;
  });
  const preview = $derived(fx ? app.snapshot?.soundPreview?.[fx.uuid] ?? null : null);
  const blocks = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'block' }> => n.kind === 'block')
  );
  const mobs = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'mob' }> => n.kind === 'mob')
  );
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!fx || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === fx.uuid);
  });
  const waveform = $derived(
    decodedPeaks.length > 0 ? decodedPeaks : preview?.waveform ?? new Array(48).fill(0.25)
  );
  const bars = $derived.by(() => {
    const total = Math.max(1, fx?.durationMs ?? 1);
    const start = Math.min(trimStartDraft, trimEndDraft);
    const end = Math.max(trimStartDraft, trimEndDraft);
    const fi = Math.min(fadeInDraft, Math.max(0, end - start));
    const fo = Math.min(fadeOutDraft, Math.max(0, end - start));
    return waveform.map((amp, i) => {
      const center = ((i + 0.5) / waveform.length) * total;
      const inTrim = center >= start && center <= end;
      const inFade =
        inTrim && ((fi > 0 && center < start + fi) || (fo > 0 && center > end - fo));
      return { amp: Math.max(0.08, Math.min(1, amp)), inTrim, inFade };
    });
  });
  const trimmedMs = $derived(Math.max(0, trimEndDraft - trimStartDraft));
  const startPct = $derived(
    fx && fx.durationMs > 0 ? Math.max(0, Math.min(100, (trimStartDraft / fx.durationMs) * 100)) : 0
  );
  const endPct = $derived(
    fx && fx.durationMs > 0 ? Math.max(0, Math.min(100, (trimEndDraft / fx.durationMs) * 100)) : 100
  );

  function syncFrom(s: SoundNode | null) {
    if (!s) return;
    untrack(() => {
      nameFaDraft = s.nameFa;
      nameEnDraft = s.nameEn;
      categoryDraft = s.category;
      subtitleFaDraft = s.subtitleFa;
      subtitleEnDraft = s.subtitleEn;
      volumeDraft = Number(s.volume.toFixed(3));
      pitchDraft = Number(s.pitch.toFixed(3));
      musicDiscDraft = s.musicDisc;
      discComparatorDraft = s.discComparatorOutput;
      wireBlockDraft = s.wireBlockUuid ?? '';
      trimStartDraft = s.trimStartMs;
      trimEndDraft = s.trimEndMs;
      fadeInDraft = s.fadeInMs;
      fadeOutDraft = s.fadeOutMs;
      provLicense = s.provenance.license;
      provAuthor = s.provenance.author;
      provNote = s.provenance.note;
    });
  }

  $effect(() => {
    const uuid = fx?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    stopPlayback();
    syncFrom(fx);
  });

  $effect(() => {
    const s = fx;
    if (!s) return;
    const key = `${s.uuid}:${s.oggBase64.length}:${s.oggBase64.slice(0, 24)}`;
    if (key === decodedKey) return;
    decodedKey = key;
    decodedPeaks = [];
    decodedBuffer = null;
    void decodePeaks(s, key);
  });

  $effect(() => {
    return () => stopPlayback();
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function safeCategoryLegend(c: SoundCategory): string {
    return CATEGORIES.find((x) => x.id === c)?.hint ?? '';
  }

  function base64ToBytes(text: string): Uint8Array {
    const bin = atob(text);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i += 1) out[i] = bin.charCodeAt(i);
    return out;
  }

  function bytesToBase64(bytes: Uint8Array): string {
    let bin = '';
    const chunk = 0x8000;
    for (let i = 0; i < bytes.length; i += chunk) {
      bin += String.fromCharCode(...bytes.subarray(i, i + chunk));
    }
    return btoa(bin);
  }

  function getAudioCtx(): AudioContext {
    if (!audioCtx) {
      const Ctor = window.AudioContext ?? (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      audioCtx = new Ctor();
    }
    return audioCtx;
  }

  async function decodePeaks(s: SoundNode, key: string) {
    try {
      const bytes = base64ToBytes(s.oggBase64);
      const ctx = getAudioCtx();
      const buf = await ctx.decodeAudioData(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer);
      if (decodedKey !== key) return;
      decodedBuffer = buf;
      const data = buf.getChannelData(0);
      const count = 48;
      const step = Math.max(1, Math.floor(data.length / count));
      const peaks: number[] = [];
      for (let b = 0; b < count; b += 1) {
        let peak = 0;
        const from = b * step;
        const to = Math.min(data.length, from + step);
        for (let i = from; i < to; i += 1) peak = Math.max(peak, Math.abs(data[i]));
        peaks.push(peak);
      }
      const max = Math.max(...peaks, 0.0001);
      decodedPeaks = peaks.map((p) => Math.max(0.08, Math.min(1, p / max)));
    } catch {
      if (decodedKey === key) decodedPeaks = [];
    }
  }

  function clearTimer() {
    if (playTimer) {
      clearInterval(playTimer);
      playTimer = null;
    }
  }

  function stopPlayback() {
    clearTimer();
    if (activeSource) {
      try {
        activeSource.onended = null;
        activeSource.stop();
      } catch {}
      try {
        activeSource.disconnect();
      } catch {}
      activeSource = null;
    }
    if (activeGain) {
      try {
        activeGain.disconnect();
      } catch {}
      activeGain = null;
    }
    if (htmlAudio) {
      try {
        htmlAudio.onended = null;
        htmlAudio.pause();
        URL.revokeObjectURL(htmlAudio.src);
      } catch {}
      htmlAudio = null;
    }
    playing = false;
  }

  function finishPlayback() {
    clearTimer();
    if (activeSource) {
      try {
        activeSource.onended = null;
        activeSource.disconnect();
      } catch {}
      activeSource = null;
    }
    if (activeGain) {
      try {
        activeGain.disconnect();
      } catch {}
      activeGain = null;
    }
    if (htmlAudio) {
      try {
        htmlAudio.onended = null;
        htmlAudio.pause();
        URL.revokeObjectURL(htmlAudio.src);
      } catch {}
      htmlAudio = null;
    }
    playing = false;
    playheadMs = trimEndDraft;
  }

  function startPlayheadTimer(startMs: number, trimmed: number, endMs: number) {
    clearTimer();
    const started = performance.now();
    playTimer = setInterval(() => {
      playheadMs = Math.min(endMs, Math.round(startMs + (performance.now() - started)));
      if (performance.now() - started >= trimmed + 80) finishPlayback();
    }, 40);
  }

  async function startPlayback() {
    if (!fx) return;
    if (playing) {
      stopPlayback();
      return;
    }
    const start = Math.max(0, Math.min(trimStartDraft, trimEndDraft));
    const end = Math.max(trimStartDraft, trimEndDraft);
    const trimmed = Math.max(1, end - start);
    const fi = Math.max(0, Math.min(fadeInDraft, trimmed));
    const fo = Math.max(0, Math.min(fadeOutDraft, Math.max(0, trimmed - fi)));
    const vol = Math.max(0, Math.min(1, Number(volumeDraft) || 0));
    const rate = Math.max(0.5, Math.min(2, Number(pitchDraft) || 1));
    try {
      const ctx = getAudioCtx();
      if (ctx.state === 'suspended') {
        void ctx.resume().catch(() => {});
      }
      let buf = decodedBuffer;
      if (!buf) {
        const bytes = base64ToBytes(fx.oggBase64);
        buf = await ctx.decodeAudioData(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer);
      }
      const src = ctx.createBufferSource();
      src.buffer = buf;
      src.playbackRate.value = rate;
      const gain = ctx.createGain();
      const now = ctx.currentTime;
      const endAt = now + trimmed / 1000;
      gain.gain.setValueAtTime(fi > 0 ? 0.0001 : vol, now);
      if (fi > 0) gain.gain.linearRampToValueAtTime(vol, now + fi / 1000);
      if (fo > 0) {
        const fadeStart = Math.max(now + fi / 1000, endAt - fo / 1000);
        gain.gain.setValueAtTime(vol, fadeStart);
        gain.gain.linearRampToValueAtTime(0.0001, endAt);
      }
      src.connect(gain);
      gain.connect(ctx.destination);
      activeSource = src;
      activeGain = gain;
      playMode = 'webaudio';
      playing = true;
      playCount += 1;
      playheadMs = start;
      src.onended = () => {
        if (activeSource === src) finishPlayback();
      };
      src.start(now, start / 1000, trimmed / 1000);
      startPlayheadTimer(start, trimmed, end);
    } catch {
      // Fallback for browsers/webviews without Vorbis decodeAudioData: native <audio>.
      try {
        const bytes = base64ToBytes(fx.oggBase64);
        const blob = new Blob([bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer], { type: 'audio/ogg' });
        const url = URL.createObjectURL(blob);
        const audio = new Audio(url);
        audio.volume = vol;
        audio.playbackRate = rate;
        audio.currentTime = start / 1000;
        htmlAudio = audio;
        playMode = 'audio';
        playing = true;
        playCount += 1;
        playheadMs = start;
        audio.onended = () => {
          if (htmlAudio === audio) finishPlayback();
        };
        await audio.play();
        startPlayheadTimer(start, trimmed, end);
      } catch (err) {
        finishPlayback();
        app.notify('error', 'پخش صدا توی این مرورگر شروع نشد.', String(err));
      }
    }
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !fx) return null;
    return {
      code: 'command.sound',
      severity: 'error',
      nodeUuid: fx.uuid,
      path: '',
      field: local.field ?? '',
      messageFa: local.message,
      technical: '',
      fix: null
    } as ValidationIssue;
  }

  function issuesFor(field: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field === field);
    const local = localIssue();
    if (local && local.field === field && !out.some((i) => i.messageFa === local.messageFa)) out.push(local);
    return out;
  }

  async function setField(update: SoundFieldUpdate) {
    if (!fx) return;
    await app.runCommand({ cmd: 'SetSoundField', uuid: fx.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn' | 'subtitleFa' | 'subtitleEn', value: string) {
    if (!fx) return;
    const v = value.trim();
    if (v !== fx[field]) await setField({ field, value: v } as SoundFieldUpdate);
  }

  async function commitNumber(field: 'volume' | 'pitch' | 'discComparatorOutput', raw: string | number) {
    if (!fx) return;
    const parsed = Number(raw);
    if (!Number.isFinite(parsed)) return;
    const v = field === 'discComparatorOutput' ? Math.round(parsed) : parsed;
    if (v === fx[field]) return;
    if (field === 'volume') volumeDraft = v;
    else if (field === 'pitch') pitchDraft = v;
    else discComparatorDraft = v;
    await setField({ field, value: v } as SoundFieldUpdate);
  }

  async function commitCategory(value: string) {
    categoryDraft = value as SoundCategory;
    if (fx && value !== fx.category) await setField({ field: 'category', value: value as SoundCategory });
  }

  async function commitTrim() {
    if (!fx) return;
    const payload = {
      cmd: 'TrimSound' as const,
      uuid: fx.uuid,
      trimStartMs: Math.round(trimStartDraft),
      trimEndMs: Math.round(trimEndDraft),
      fadeInMs: Math.round(fadeInDraft),
      fadeOutMs: Math.round(fadeOutDraft)
    };
    if (
      payload.trimStartMs === fx.trimStartMs &&
      payload.trimEndMs === fx.trimEndMs &&
      payload.fadeInMs === fx.fadeInMs &&
      payload.fadeOutMs === fx.fadeOutMs
    ) {
      return;
    }
    await app.runCommand(payload);
  }

  async function commitMusicDisc(value: boolean) {
    musicDiscDraft = value;
    if (fx && value !== fx.musicDisc) await setField({ field: 'musicDisc', value });
  }

  async function commitWireBlock(value: string) {
    wireBlockDraft = value;
    const next = value || null;
    if (fx && next !== fx.wireBlockUuid) {
      await setField({ field: 'wireBlockUuid', value: next });
    }
  }

  async function commitProvenance() {
    if (!fx) return;
    const next: Provenance = {
      ...fx.provenance,
      license: provLicense,
      author: provAuthor.trim(),
      note: provNote.trim()
    };
    if (
      next.license !== fx.provenance.license ||
      next.author !== fx.provenance.author ||
      next.note !== fx.provenance.note
    ) {
      await setField({ field: 'provenance', value: next });
    }
  }

  async function wireMob(mob: MobNode, field: 'ambientSound' | 'hurtSound' | 'deathSound') {
    if (!fx || mob[field] === fx.id) return;
    await app.runCommand({
      cmd: 'SetMobField',
      uuid: mob.uuid,
      update: { field, value: fx.id } as never
    });
  }

  async function importSound(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    importBusy = true;
    importError = null;
    try {
      const buf = await file.arrayBuffer();
      const sourceBase64 = bytesToBase64(new Uint8Array(buf));
      const modId = app.snapshot?.project.meta.modId ?? 'mod';
      let base = file.name
        .replace(/\.(ogg|oga|wav|mp3)$/i, '')
        .replace(/[^a-zA-Z0-9_]+/g, '_')
        .replace(/^_+|_+$/g, '')
        .toLowerCase();
      if (!base) base = 'sound_import';
      let id = `${modId}:${base}`;
      const existing = new Set(app.sortedNodes().filter((n) => n.kind === 'sound').map((n) => n.id));
      let n = 2;
      while (existing.has(id)) {
        id = `${modId}:${base}_${n}`;
        n += 1;
      }
      const outcome = await app.runCommand({
        cmd: 'ImportSound',
        id,
        nameFa: `صدای ${base}`,
        nameEn: base,
        sourceBase64,
        fileName: file.name,
        category: 'master',
        license: newLicense,
        author: newAuthor.trim() || 'سازندهٔ مود',
        note: 'واردشده از فایل کاربر؛ مجوز توسط کاربر ثبت شد.'
      } as never);
      if (!outcome) {
        importError = app.errorField?.message ?? 'وارد کردن فایل صدا نشد.';
        return;
      }
      const uuid = outcome.createdNodes?.[0];
      if (uuid) app.select(uuid, 'sounds');
      creating = false;
    } catch (err) {
      importError = 'خواندن فایل صدا نشد؛ دوباره انتخابش کن.';
      void err;
    } finally {
      importBusy = false;
      input.value = '';
    }
  }

  async function removeSound() {
    if (!fx) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: fx.uuid });
    if (outcome) {
      app.notify('info', 'صدا حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = sounds.find((s) => s.uuid !== fx.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  function exportFiles(s: SoundNode): string[] {
    const mod = app.snapshot?.project.meta.modId ?? 'mod';
    const path = s.id.split(':')[1] ?? s.id;
    const files = [`assets/${mod}/sounds/${path}.ogg`, `assets/${mod}/sounds.json`];
    if (s.musicDisc) {
      files.push(`data/${mod}/jukebox_song/${path}.json`);
      files.push(`assets/${mod}/textures/item/music_disc_${path}.png`);
      files.push(`assets/${mod}/models/item/music_disc_${path}.json`);
    }
    if (s.wireBlockUuid) files.push(`data/${mod}/block_sound_set/${path}.json`);
    return files;
  }

  const soundPath = $derived(fx ? fx.id.split(':')[1] ?? fx.id : '');
  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
</script>

{#if !fx}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="sound" size={38} /></div>
      <h3>هنوز صدایی وارد نکردی</h3>
      <p>
        یه فایل OGG وربیس (مونو یا استریو، ۸ تا ۴۸ کیلوهرتز، حداکثر ۳۰ ثانیه) وارد کن تا بشه صدای بلوک، موجود یا
        دیسک موسیقی. بلاکیا فایل رو همون‌جوری صادر می‌کنه و مجوزش رو ثبت می‌کنه.
      </p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-sound">
        <Icon name="plus" size={14} /> وارد کردن صدا
      </button>
      {#if creating}
        <div class="create-card" data-testid="sound-create-card">
          <div class="two-col">
            <div class="field">
              <label for="sound-import-license">مجوز فایل</label>
              <select id="sound-import-license" class="select" bind:value={newLicense} data-testid="sound-import-license">
                {#each LICENSES as lic (lic)}
                  <option value={lic}>{lic === 'User-owned' ? 'مال خودم / مجوز دارم' : lic}</option>
                {/each}
              </select>
            </div>
            <div class="field">
              <label for="sound-import-author">سازندهٔ صدا</label>
              <input id="sound-import-author" class="input" bind:value={newAuthor} data-testid="sound-import-author" />
            </div>
          </div>
          <label class="btn primary small import-label" class:disabled={importBusy}>
            <Icon name="export" size={13} />
            {importBusy ? 'داره وارد می‌شه…' : 'انتخاب فایل OGG'}
            <input
              type="file"
              accept=".ogg,.oga,audio/ogg"
              class="sr-file"
              onchange={importSound}
              disabled={importBusy}
              data-testid="sound-import-file"
            />
          </label>
          <span class="hint">
            WAV یا MP3 مستقیم پذیرفته نمی‌شه؛ اول با Audacity یا ابزار دلخواهت به OGG وربیس تبدیلش کن. بلاکیا مبدل
            صوتی همراهش نداره.
          </span>
          {#if importError}
            <div class="field-error" data-testid="sound-import-error"><Icon name="warning" size={12} /> {importError}</div>
          {/if}
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="sound-panel" data-testid="sound-section">
    <header class="sound-head">
      <div class="row">
        <span class="s-ico"><Icon name="sound" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ صدا {fx.nameFa || fx.nameEn}</h3>
          <div class="ltr mono faint tiny">{fx.id}</div>
        </div>
        <button class="btn small" onclick={() => (creating = !creating)} data-testid="sound-import-toggle">
          <Icon name="plus" size={13} /> صدای تازه
        </button>
        <button class="icon-btn danger" onclick={removeSound} aria-label="حذف صدا" data-testid="sound-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="sound-pills">
        <span class="pill accent">{CATEGORIES.find((c) => c.id === categoryDraft)?.label}</span>
        <span class="pill">{fa((fx.durationMs ?? 0) / 1000)} ثانیه</span>
        <span class="pill">{fx.channels === 1 ? 'مونو' : 'استریو'} · {fa(fx.sampleRate)} هرتز</span>
        <span class="pill">{fx.oggFileName}</span>
      </div>
    </header>

    {#if creating}
      <div class="create-card" data-testid="sound-create-card">
        <div class="two-col">
          <div class="field">
            <label for="sound-import-license">مجوز فایل</label>
            <select id="sound-import-license" class="select" bind:value={newLicense} data-testid="sound-import-license">
              {#each LICENSES as lic (lic)}
                <option value={lic}>{lic === 'User-owned' ? 'مال خودم / مجوز دارم' : lic}</option>
              {/each}
            </select>
          </div>
          <div class="field">
            <label for="sound-import-author">سازندهٔ صدا</label>
            <input id="sound-import-author" class="input" bind:value={newAuthor} data-testid="sound-import-author" />
          </div>
        </div>
        <label class="btn primary small import-label" class:disabled={importBusy}>
          <Icon name="export" size={13} />
          {importBusy ? 'داره وارد می‌شه…' : 'انتخاب فایل OGG'}
          <input
            type="file"
            accept=".ogg,.oga,audio/ogg"
            class="sr-file"
            onchange={importSound}
            disabled={importBusy}
            data-testid="sound-import-file"
          />
        </label>
        <span class="hint">
          WAV یا MP3 مستقیم پذیرفته نمی‌شه؛ اول با Audacity یا ابزار دلخواهت به OGG وربیس تبدیلش کن. بلاکیا مبدل
          صوتی همراهش نداره.
        </span>
        {#if importError}
          <div class="field-error" data-testid="sound-import-error"><Icon name="warning" size={12} /> {importError}</div>
        {/if}
        <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
      </div>
    {/if}

    <section class="card" data-testid="sound-waveform-section">
      <div class="section-row">
        <div>
          <div class="section-title">شکل موج، برش و محو تدریجی</div>
          <span class="hint">روی موج می‌بینی از کجای صدا شروع و کجا تموم بشه؛ محو شدن اول و آخر نرمش می‌کنه.</span>
        </div>
        <button
          class="btn small primary"
          onclick={startPlayback}
          data-testid="sound-play"
          data-playing={playing}
          data-play-count={playCount}
          data-play-mode={playMode}
        >
          <Icon name={playing ? 'close' : 'play'} size={13} />
          {playing ? 'توقف' : 'پخش نمونه'}
        </button>
      </div>
      <div
        class="waveform"
        data-testid="sound-waveform"
        data-waveform-bars={bars.length}
        data-trimmed-ms={trimmedMs}
        data-playing={playing}
        data-play-count={playCount}
        data-playhead-ms={playheadMs}
        data-play-mode={playMode}
      >
        <div class="wave-bars" aria-hidden="true">
          {#each bars as bar, i (i)}
            <span
              class="wave-bar"
              class:trimmed={bar.inTrim}
              class:fade={bar.inFade}
              style={`height:${Math.round(bar.amp * 100)}%`}
              data-testid="sound-wave-bar"
            ></span>
          {/each}
        </div>
        <div
          class="trim-window"
          style={`left:${startPct}%;width:${Math.max(0, endPct - startPct)}%`}
          data-testid="sound-waveform-trim"
        ></div>
        {#if playing}
          <div
            class="playhead"
            style={`left:${fx.durationMs > 0 ? Math.max(0, Math.min(100, (playheadMs / fx.durationMs) * 100)) : 0}%`}
          ></div>
        {/if}
      </div>
      <div class="timing-note" data-testid="sound-trim-note">
        <Icon name="info" size={13} />
        بخش پخش‌شده از {fa(trimStartDraft)} تا {fa(trimEndDraft)} میلی‌ثانیه‌ست ({fa(trimmedMs)} میلی‌ثانیه)؛ محو شدن
        اول {fa(fadeInDraft)} و محو شدن آخر {fa(fadeOutDraft)} میلی‌ثانیه‌ست.
      </div>
      <div class="two-col">
        <div class="field">
          <label for="sound-trim-start">شروع برش (میلی‌ثانیه)</label>
          <input
            id="sound-trim-start"
            class="input"
            type="number"
            min="0"
            max={fx.durationMs}
            bind:value={trimStartDraft}
            onchange={commitTrim}
            data-testid="sound-trim-start"
          />
        </div>
        <div class="field">
          <label for="sound-trim-end">پایان برش (میلی‌ثانیه)</label>
          <input
            id="sound-trim-end"
            class="input"
            type="number"
            min="0"
            max={fx.durationMs}
            bind:value={trimEndDraft}
            onchange={commitTrim}
            data-testid="sound-trim-end"
          />
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="sound-fade-in">محو شدن اول (میلی‌ثانیه)</label>
          <input
            id="sound-fade-in"
            class="input"
            type="number"
            min="0"
            bind:value={fadeInDraft}
            onchange={commitTrim}
            data-testid="sound-fade-in"
          />
        </div>
        <div class="field">
          <label for="sound-fade-out">محو شدن آخر (میلی‌ثانیه)</label>
          <input
            id="sound-fade-out"
            class="input"
            type="number"
            min="0"
            bind:value={fadeOutDraft}
            onchange={commitTrim}
            data-testid="sound-fade-out"
          />
        </div>
      </div>
      {#each issuesFor('trimStartMs').concat(issuesFor('trimEndMs'), issuesFor('fadeInMs'), issuesFor('fadeOutMs')) as e (e.code + e.field + e.messageFa)}
        <div class="field-error" data-testid="sound-trim-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
      <span class="hint small-note">
        برش و محو توی پیش‌نمایش و پروژه ذخیره می‌شن؛ فایل OGG بدون تغییر صادر می‌شه چون بلاکیا کدک Vorbis نداره.
        بلندی و زیر و بمی صدا به‌صورت پیش‌فرض توی sounds.json اعمال می‌شن.
      </span>
    </section>

    <section class="card" data-testid="sound-identity-section">
      <div class="section-title">اسم، دسته و زیرنویس</div>
      <div class="two-col">
        <div class="field">
          <label for="sound-name-fa">اسم فارسی</label>
          <input id="sound-name-fa" class="input" bind:value={nameFaDraft} onchange={() => commitText('nameFa', nameFaDraft)} data-testid="sound-name-fa" />
          {#each issuesFor('nameFa') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="sound-name-en">اسم انگلیسی</label>
          <input id="sound-name-en" class="input ltr" bind:value={nameEnDraft} onchange={() => commitText('nameEn', nameEnDraft)} data-testid="sound-name-en" />
        </div>
      </div>
      <div class="field">
        <label for="sound-category">دستهٔ صدا</label>
        <select
          id="sound-category"
          class="select"
          value={categoryDraft}
          onchange={(e) => commitCategory((e.currentTarget as HTMLSelectElement).value)}
          data-testid="sound-category"
        >
          {#each CATEGORIES as c (c.id)}<option value={c.id}>{c.label}</option>{/each}
        </select>
        <span class="hint">{safeCategoryLegend(categoryDraft)} این دسته توی خود بازی صدا رو زیر کنترل صدای همون بخش می‌بره.</span>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="sound-subtitle-fa">زیرنویس فارسی</label>
          <input
            id="sound-subtitle-fa"
            class="input"
            bind:value={subtitleFaDraft}
            onchange={() => commitText('subtitleFa', subtitleFaDraft)}
            data-testid="sound-subtitle-fa"
          />
          {#each issuesFor('subtitleFa') as e (e.code + e.messageFa)}
            <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="sound-subtitle-issue">
              <Icon name="warning" size={12} /> {e.messageFa}
            </div>
          {/each}
        </div>
        <div class="field">
          <label for="sound-subtitle-en">زیرنویس انگلیسی</label>
          <input
            id="sound-subtitle-en"
            class="input ltr"
            bind:value={subtitleEnDraft}
            onchange={() => commitText('subtitleEn', subtitleEnDraft)}
            data-testid="sound-subtitle-en"
          />
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="sound-volume">صدای پیش‌فرض (۰ تا ۱)</label>
          <input
            id="sound-volume"
            class="input"
            type="number"
            step="0.05"
            min="0"
            max="1"
            bind:value={volumeDraft}
            onchange={(e) => commitNumber('volume', (e.currentTarget as HTMLInputElement).value)}
            data-testid="sound-volume"
          />
          <span class="hint">۱ یعنی با صدای کاملِ خود فایل؛ ۰٫۵ نصف.</span>
          {#each issuesFor('volume') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="sound-volume-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="sound-pitch">زیر و بمی (۰٫۵ تا ۲)</label>
          <input
            id="sound-pitch"
            class="input"
            type="number"
            step="0.05"
            min="0.5"
            max="2"
            bind:value={pitchDraft}
            onchange={(e) => commitNumber('pitch', (e.currentTarget as HTMLInputElement).value)}
            data-testid="sound-pitch"
          />
          <span class="hint">۱ یعنی طبیعی؛ کمتر بم‌تر و بیشتر زیرتر.</span>
          {#each issuesFor('pitch') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="sound-pitch-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="sound-disc-section">
      <div class="section-row">
        <div>
          <div class="section-title">دیسک موسیقی (پیش‌تغییر آماده)</div>
          <span class="hint">با روشن کردن این گزینه، یه آیتم دیسک با آهنگ گرامافون و آیکون خودکار ساخته می‌شه.</span>
        </div>
        <button
          class="toggle"
          class:on={musicDiscDraft}
          role="switch"
          aria-checked={musicDiscDraft}
          onclick={() => commitMusicDisc(!musicDiscDraft)}
          data-testid="sound-music-disc"
        >
          <span class="knob"></span>
          {musicDiscDraft ? 'روشن' : 'خاموش'}
        </button>
      </div>
      {#if musicDiscDraft}
        <div class="disc-box" data-testid="sound-disc-preview">
          {#if preview && preview.discIcon.length > 0}
            <PixelSwatch pixels={preview.discIcon} size={16} display={54} radius={12} label="آیکون دیسک" />
          {/if}
          <div class="grow">
            <div class="disc-name">{preview?.discNameFa ?? 'دیسک موسیقی'}</div>
            <div class="ltr mono faint tiny">{preview?.discItemId ?? `${modId}:music_disc_${soundPath}`}</div>
            <div class="disc-meta">
              <span class="pill">آهنگ: {modId}:{soundPath}</span>
              <span class="pill">طول: {fa(fx.durationMs / 1000)} ثانیه</span>
            </div>
          </div>
        </div>
        <div class="field">
          <label for="sound-disc-comparator">خروجی مقایسه‌گر (۱ تا ۱۵)</label>
          <input
            id="sound-disc-comparator"
            class="input"
            type="number"
            min="1"
            max="15"
            bind:value={discComparatorDraft}
            onchange={(e) => commitNumber('discComparatorOutput', (e.currentTarget as HTMLInputElement).value)}
            data-testid="sound-disc-comparator"
          />
          <span class="hint">عددی که مقایسه‌گر کنار گرامافون وقتی این دیسک می‌خونه نشون می‌ده؛ مثل دیسک‌های اصلی ۱۱ خوبه.</span>
          {#each issuesFor('discComparatorOutput').concat(issuesFor('musicDisc')) as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="sound-disc-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      {:else}
        <div class="timing-note">
          <Icon name="info" size={13} />
          فعلاً آیتم دیسک ساخته نمی‌شه؛ صدا فقط به‌عنوان یه صدای معمولی توی sounds.json صادر می‌شه.
        </div>
      {/if}
    </section>

    <section class="card" data-testid="sound-wiring-section">
      <div class="section-title">اتصال به بلوک و موجود</div>
      <span class="hint">می‌تونی این صدا رو صدای شکستن/گذاشتن یه بلوک یا صدای محیطی/آسیب/مرگ یه موجود کنی.</span>
      <div class="field">
        <label for="sound-wire-block">بلوکی که این صدا رو پخش کنه</label>
        <select
          id="sound-wire-block"
          class="select"
          value={wireBlockDraft}
          onchange={(e) => commitWireBlock((e.currentTarget as HTMLSelectElement).value)}
          data-testid="sound-wire-block"
        >
          <option value="">بدون اتصال به بلوک</option>
          {#each blocks as b (b.uuid)}
            <option value={b.uuid}>{b.nameFa || b.nameEn} — {b.id}</option>
          {/each}
        </select>
        <div class="timing-note" data-testid="sound-wiring-note">
          <Icon name="info" size={13} />
          {#if !wireBlockDraft}
            هیچ بلوکی به این صدا وصل نیست.
          {:else if preview?.wiredBlockId}
            بلوک «{preview.wiredBlockId}» موقع شکستن، گذاشتن، ضربه زدن، راه رفتن و افتادن این صدا رو پخش می‌کنه.
          {:else}
            بلک انتخاب‌شده پیدا نشد؛ یه بلوک تازه انتخاب کن.
          {/if}
        </div>
        {#each issuesFor('wireBlockUuid') as e (e.code + e.field + e.messageFa)}
          <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="sound-wiring-issue">
            <Icon name="warning" size={12} /> {e.messageFa}
          </div>
        {/each}
      </div>
      <div class="mob-wiring">
        {#if mobs.length === 0}
          <span class="hint">هنوز موجودی توی پروژه نیست؛ از بخش «موجودها» بسازش تا بشه صداش رو وصل کرد.</span>
        {:else}
          {#each mobs as mob (mob.uuid)}
            <div class="mob-row" data-testid="sound-wire-mob-row">
              <div class="grow">
                <div class="mob-name">{mob.nameFa || mob.nameEn}</div>
                <div class="ltr mono faint tiny">{mob.id}</div>
              </div>
              <button
                class="chip"
                class:active={mob.ambientSound === fx.id}
                onclick={() => wireMob(mob, 'ambientSound')}
                data-testid={`sound-wire-mob-ambient-${mob.id}`}
              >محیطی</button>
              <button
                class="chip"
                class:active={mob.hurtSound === fx.id}
                onclick={() => wireMob(mob, 'hurtSound')}
                data-testid={`sound-wire-mob-hurt-${mob.id}`}
              >آسیب</button>
              <button
                class="chip"
                class:active={mob.deathSound === fx.id}
                onclick={() => wireMob(mob, 'deathSound')}
                data-testid={`sound-wire-mob-death-${mob.id}`}
              >مرگ</button>
            </div>
          {/each}
        {/if}
        {#if preview && preview.wiredMobLabels.length > 0}
          <span class="hint">صدای این موجودها الان از همین فایل میاد: {preview.wiredMobLabels.join('، ')}</span>
        {/if}
      </div>
    </section>

    <section class="card" data-testid="sound-provenance-section">
      <div class="section-title">مجوز و سازندهٔ فایل صدا</div>
      <div class="two-col">
        <div class="field">
          <label for="sound-prov-license">مجوز</label>
          <select id="sound-prov-license" class="select" bind:value={provLicense} onchange={commitProvenance} data-testid="sound-prov-license">
            {#each LICENSES as lic (lic)}
              <option value={lic}>{lic === 'User-owned' ? 'مال خودم / مجوز دارم' : lic}</option>
            {/each}
          </select>
        </div>
        <div class="field">
          <label for="sound-prov-author">سازنده</label>
          <input id="sound-prov-author" class="input" bind:value={provAuthor} onchange={commitProvenance} data-testid="sound-prov-author" />
        </div>
      </div>
      <div class="field">
        <label for="sound-prov-note">توضیح منبع</label>
        <input id="sound-prov-note" class="input" bind:value={provNote} onchange={commitProvenance} data-testid="sound-prov-note" />
      </div>
      {#each issuesFor('provenance') as e (e.code + e.messageFa)}
        <div class="field-error" data-testid="sound-prov-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
      <div class="prov-line">
        <span class="pill">منبع: {fx.provenance.source}</span>
        <span class="pill">تاریخ: {fx.provenance.date}</span>
      </div>
    </section>

    <section class="card" data-testid="sound-export-section">
      <div class="section-title">فایل‌های خروجی این صدا</div>
      <div class="file-list">
        {#each exportFiles(fx) as file (file)}
          <code class="file-chip ltr mono">{file}</code>
        {/each}
      </div>
      <span class="hint">زیرنویس‌ها توی fa_ir.json و en_us.json می‌آن و صدای پخش‌شده توی preview اعمال برش و محو رو نشون می‌ده.</span>
    </section>
  </div>
{/if}

<style>
  .sound-panel {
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
  .sound-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 211, 138, 0.3);
    background: linear-gradient(180deg, rgba(255, 211, 138, 0.1), rgba(255, 211, 138, 0.02));
  }
  .sound-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .s-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    background: rgba(255, 211, 138, 0.14);
    border: 1px solid rgba(255, 211, 138, 0.34);
    flex: 0 0 auto;
  }
  .sound-pills,
  .disc-meta,
  .prov-line {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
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
  .waveform {
    position: relative;
    height: 96px;
    padding: 8px 6px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: radial-gradient(circle at 30% 50%, rgba(255, 180, 84, 0.12), rgba(3, 7, 12, 0.72));
    overflow: hidden;
  }
  .wave-bars {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 100%;
    width: 100%;
  }
  .wave-bar {
    flex: 1 1 0;
    min-width: 1px;
    min-height: 3px;
    border-radius: 2px;
    background: rgba(150, 170, 196, 0.28);
    transition: background 140ms ease, opacity 140ms ease;
  }
  .wave-bar.trimmed {
    background: linear-gradient(180deg, #ffd38a, #ff9a3c);
  }
  .wave-bar.trimmed.fade {
    opacity: 0.55;
    background: linear-gradient(180deg, #ffe3b8, #d9863a);
  }
  .trim-window {
    position: absolute;
    top: 0;
    bottom: 0;
    border-left: 1px dashed rgba(255, 211, 138, 0.8);
    border-right: 1px dashed rgba(255, 211, 138, 0.8);
    background: rgba(255, 180, 84, 0.06);
    pointer-events: none;
  }
  .playhead {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    background: #fff4dc;
    box-shadow: 0 0 10px rgba(255, 196, 110, 0.9);
    pointer-events: none;
  }
  .timing-note {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding: 7px 8px;
    border-radius: 9px;
    border: 1px solid rgba(255, 180, 84, 0.25);
    background: rgba(255, 180, 84, 0.06);
    color: #ffe0b5;
    font-size: 10.5px;
    line-height: 1.7;
  }
  .small-note {
    font-size: 10px;
    line-height: 1.7;
  }
  .field-warning {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    color: #ffd38a;
    font-size: 11px;
    line-height: 1.6;
  }
  .toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: rgba(5, 9, 15, 0.55);
    color: var(--muted);
    font-size: 11px;
    cursor: pointer;
    flex: 0 0 auto;
  }
  .toggle .knob {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #6d7484;
    transition: background 160ms ease, box-shadow 160ms ease;
  }
  .toggle.on {
    color: #1b1005;
    background: var(--accent);
    border-color: rgba(255, 224, 170, 0.7);
    font-weight: 700;
  }
  .toggle.on .knob {
    background: #1b1005;
    box-shadow: 0 0 8px rgba(255, 255, 255, 0.4);
  }
  .disc-box {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 211, 138, 0.28);
    background: radial-gradient(circle at 20% 50%, rgba(255, 180, 84, 0.14), rgba(3, 7, 12, 0.6));
  }
  .disc-name {
    font-size: 12.5px;
    font-weight: 700;
  }
  .disc-meta {
    margin-top: 5px;
  }
  .mob-wiring {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .mob-row {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 6px 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.35);
  }
  .mob-name {
    font-size: 11.5px;
    font-weight: 600;
  }
  .chip {
    padding: 3px 7px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: rgba(5, 9, 15, 0.5);
    color: var(--muted);
    font-size: 10px;
    cursor: pointer;
    transition: background 140ms ease, color 140ms ease;
    flex: 0 0 auto;
  }
  .chip.active {
    background: rgba(255, 180, 84, 0.22);
    border-color: rgba(255, 211, 138, 0.7);
    color: #ffe7c4;
    font-weight: 700;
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
  .import-label {
    position: relative;
    overflow: hidden;
    justify-content: center;
  }
  .sr-file {
    position: absolute;
    inset: 0;
    opacity: 0;
    cursor: pointer;
  }
  @media (max-width: 1100px) {
    .two-col {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
