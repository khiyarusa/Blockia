import { api } from './bridge';
import type { Snapshot } from './generated/Snapshot';
import type { Command } from './generated/Command';
import type { TransactionLabels } from './generated/TransactionLabels';
import type { Actor } from './generated/Actor';
import type { Node } from './generated/Node';
import type { ApplyOutcome } from './generated/ApplyOutcome';

export type ScreenName =
  | 'objects'
  | 'item'
  | 'armor'
  | 'model'
  | 'loot'
  | 'tags'
  | 'language'
  | 'tabs'
  | 'mobs'
  | 'biomes'
  | 'features'
  | 'structures'
  | 'enchantments'
  | 'effects'
  | 'particles'
  | 'sounds'
  | 'guis'
  | 'machines'
  | 'redstone'
  | 'professions'
  | 'loaders'
  | 'migration'
  | 'publish'
  | 'share'
  | 'perf'
  | 'shortcuts'
  | 'tutorial'
  | 'help'
  | 'gametests'
  | 'crash'
  | 'playtest'
  | 'crops'
  | 'fluids'
  | 'commands'
  | 'advancements'
  | 'dimensions'
  | 'imports'
  | 'standalone'
  | 'config'
  | 'java'
  | 'block'
  | 'painter'
  | 'recipe'
  | 'validation'
  | 'history'
  | 'export'
  | 'agent'
  | 'settings';

export interface ToastState {
  kind: 'ok' | 'error' | 'info';
  text: string;
  detail?: string;
  nonce: number;
}

export function registryId(node: Node): string {
  if (node.kind === 'lang_entry') return node.key;
  if (node.kind === 'food_profile') return node.itemUuid;
  if (node.kind === 'tool_profile') return node.itemUuid;
  if (node.kind === 'config_key') return node.key;
  if (node.kind === 'direct_java') return node.className;
  return node.id;
}

class AppStore {
  snapshot = $state<Snapshot | null>(null);
  screen = $state<ScreenName>('objects');
  selectedUuid = $state<string | null>(null);
  busy = $state(false);
  toast = $state<ToastState | null>(null);
  weakMode = $state(false);
  itemViewMode = $state<'inventory' | 'handheld'>('inventory');
  animationClip = $state('walk');
  animationPlaying = $state(true);
  animationSpeed = $state(1);
  panelCollapsed = $state(false);
  saving = $state(false);
  errorField = $state<{ field: string | null; message: string } | null>(null);
  lastFocusNonce = $state(0);
  #toastTimer: ReturnType<typeof setTimeout> | null = null;

  async init() {
    try {
      const snap = await api.snapshot();
      this.#applySnapshot(snap);
      const first = this.sortedNodes()[0];
      if (first && !this.selectedUuid) this.selectedUuid = first.uuid;
      const weak = localStorage.getItem('blockia.weakPc') === '1';
      this.weakMode = weak;
      document.documentElement.classList.toggle('weak-pc', weak);
    } catch (err) {
      this.notify('error', 'به هستهٔ بلاکیا وصل نشدم. یه بار برنامه رو باز و بسته کن.', String(err));
    }
  }

  #applySnapshot(snap: Snapshot) {
    this.snapshot = snap;
    if (snap.lastError) {
      this.errorField = {
        field: snap.lastError.field ?? null,
        message: snap.lastError.messageFa
      };
    }
    if (snap.focus && snap.focus.nonce !== this.lastFocusNonce) {
      this.lastFocusNonce = snap.focus.nonce;
      if (snap.focus.screen) {
        const allowed: ScreenName[] = [
          'objects',
          'item',
          'armor',
          'model',
          'loot',
          'tags',
          'language',
          'tabs',
          'mobs',
          'biomes',
          'features',
          'structures',
          'enchantments',
          'effects',
          'particles',
          'sounds',
          'guis',
          'machines',
          'redstone',
          'professions',
          'loaders',
          'migration',
          'publish',
          'share',
          'perf',
          'shortcuts',
          'tutorial',
          'help',
          'gametests',
          'crash',
          'playtest',
          'crops',
          'fluids',
          'commands',
          'advancements',
          'dimensions',
          'imports',
          'standalone',
          'config',
          'java',
          'block',
          'painter',
          'recipe',
          'validation',
          'history',
          'export',
          'agent',
          'settings'
        ];
        if (allowed.includes(snap.focus.screen as ScreenName)) {
          this.screen = snap.focus.screen as ScreenName;
        }
      }
      if (snap.focus.nodeUuid) {
        this.selectedUuid = snap.focus.nodeUuid;
      }
      if (snap.focus.camera) {
        window.dispatchEvent(
          new CustomEvent('blockia:camera', { detail: snap.focus.camera })
        );
      }
      if (snap.focus.cursor !== undefined) {
        window.dispatchEvent(
          new CustomEvent('blockia:cursor', { detail: snap.focus.cursor })
        );
      }
    }
  }

  sortedNodes(): Node[] {
    const nodes = this.snapshot
      ? Object.values(this.snapshot.project.nodes).filter(
          (n) => n.kind !== 'food_profile' && n.kind !== 'tool_profile'
        )
      : [];
    const order: Record<string, number> = {
      item: 0,
      armor_set: 1,
      model: 2,
      block: 3,
      recipe: 4,
      loot_table: 5,
      tag_set: 6,
      creative_tab: 7,
      mob: 2.5,
      biome: 2.7,
      feature: 2.8,
      structure: 2.9,
      enchantment: 3.0,
      effect: 3.1,
      particle: 3.2,
      sound: 3.3,
      gui: 3.4,
      machine: 3.5,
      crop: 3.6,
      fluid: 3.7,
      command: 3.8,
      advancement: 3.9,
      dimension: 4.0,
      config_key: 4.1,
      direct_java: 4.2,
      texture: 8,
      lang_entry: 9
    };
    return nodes.sort((a, b) => {
      const ka = order[a.kind] ?? 9;
      const kb = order[b.kind] ?? 9;
      if (ka !== kb) return ka - kb;
      return registryId(a).localeCompare(registryId(b));
    });
  }

  node(uuid: string | null): Node | null {
    if (!uuid || !this.snapshot) return null;
    return this.snapshot.project.nodes[uuid] ?? null;
  }

  selectedNode(): Node | null {
    return this.node(this.selectedUuid);
  }

  select(uuid: string | null, screen?: ScreenName) {
    this.selectedUuid = uuid;
    if (screen) this.screen = screen;
  }

  open(screen: ScreenName) {
    this.screen = screen;
    this.panelCollapsed = false;
  }

  clearErrorField(field?: string) {
    if (!field || this.errorField?.field === field) this.errorField = null;
  }

  focusField(field: string) {
    setTimeout(() => {
      window.dispatchEvent(new CustomEvent('blockia:focus-field', { detail: { field } }));
      const el = document.querySelector<HTMLElement>(`[data-field="${field}"]`);
      if (el) {
        el.scrollIntoView({ block: 'center', behavior: 'smooth' });
        el.focus({ preventScroll: true });
        el.classList.add('field-flash');
        setTimeout(() => el.classList.remove('field-flash'), 1300);
      }
    }, 180);
  }

  notify(kind: ToastState['kind'], text: string, detail?: string) {
    this.toast = { kind, text, detail, nonce: Date.now() };
    if (this.#toastTimer) clearTimeout(this.#toastTimer);
    this.#toastTimer = setTimeout(() => {
      this.toast = null;
    }, 4200);
  }

  async runCommand(
    command: Command,
    actor: Actor = 'user',
    labels?: TransactionLabels
  ): Promise<ApplyOutcome | null> {
    this.busy = true;
    try {
      const res = await api.command(command, actor, labels);
      this.#applySnapshot(res.snapshot);
      if (!res.ok && res.error) {
        this.errorField = {
          field: res.error.field,
          message: res.error.messageFa
        };
        this.notify('error', res.error.messageFa, res.error.detail);
        return null;
      }
      this.errorField = null;
      return res.outcome ?? null;
    } catch (err) {
      this.notify('error', 'یه مشکلی پیش اومد؛ دوباره امتحان کن.', String(err));
      return null;
    } finally {
      this.busy = false;
    }
  }

  async runTransaction(
    commands: Command[],
    actor: Actor = 'user',
    labels?: TransactionLabels
  ): Promise<ApplyOutcome | null> {
    this.busy = true;
    try {
      const res = await api.transaction({ commands, actor: actor ?? null, labels: labels ?? null });
      this.#applySnapshot(res.snapshot);
      if (!res.ok && res.error) {
        this.errorField = { field: res.error.field ?? null, message: res.error.messageFa };
        this.notify('error', res.error.messageFa, res.error.detail);
        return null;
      }
      this.errorField = null;
      return res.outcome ?? null;
    } catch (err) {
      this.notify('error', 'یه مشکلی پیش اومد؛ دوباره امتحان کن.', String(err));
      return null;
    } finally {
      this.busy = false;
    }
  }

  async undo() {
    this.busy = true;
    try {
      const res = await api.undo();
      this.#applySnapshot(res.snapshot);
      if (res.ok) this.notify('info', 'آخرین کار برگشت.');
    } finally {
      this.busy = false;
    }
  }

  async redo() {
    this.busy = true;
    try {
      const res = await api.redo();
      this.#applySnapshot(res.snapshot);
      if (res.ok) this.notify('info', 'کار دوباره انجام شد.');
    } finally {
      this.busy = false;
    }
  }

  async save() {
    this.saving = true;
    try {
      const res = await api.saveProject();
      this.#applySnapshot(res.snapshot);
      this.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      this.notify('error', 'ذخیره نشد.', String(err));
    } finally {
      this.saving = false;
    }
  }

  async loadDemo() {
    this.busy = true;
    try {
      const res = await api.loadDemo();
      this.#applySnapshot(res.snapshot);
      const first = this.sortedNodes()[0];
      if (first) this.selectedUuid = first.uuid;
      this.notify('ok', res.messageFa);
    } finally {
      this.busy = false;
    }
  }

  toggleWeakMode() {
    this.weakMode = !this.weakMode;
    localStorage.setItem('blockia.weakPc', this.weakMode ? '1' : '0');
    document.documentElement.classList.toggle('weak-pc', this.weakMode);
  }

  handleFocus(snap: Snapshot) {
    this.#applySnapshot(snap);
  }
}

export const app = new AppStore();
