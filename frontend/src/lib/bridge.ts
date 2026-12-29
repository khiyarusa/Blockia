// Thin typed bridge to the Rust core. Browser preview/screenshots go through
// the local Rust devserver `/api/*`; the Tauri shell routes the same requests
// through one typed Rust command. No project state or heavy logic lives here.
import type { ActionResponse } from './generated/ActionResponse';
import type { Command } from './generated/Command';
import type { TransactionRequest } from './generated/TransactionRequest';
import type { SuggestIdResponse } from './generated/SuggestIdResponse';
import type { SimpleResponse } from './generated/SimpleResponse';
import type { Snapshot } from './generated/Snapshot';
import type { AgentKeyRequest } from './generated/AgentKeyRequest';
import type { AgentKeyResponse } from './generated/AgentKeyResponse';
import type { AgentRunRequest } from './generated/AgentRunRequest';
import type { AgentRunResponse } from './generated/AgentRunResponse';
import type { AgentFixLoopRequest } from './generated/AgentFixLoopRequest';
import type { AgentFixLoopResponse } from './generated/AgentFixLoopResponse';
import type { ImportAnalyzeRequest } from './generated/ImportAnalyzeRequest';
import type { ImportAnalyzeResponse } from './generated/ImportAnalyzeResponse';
import type { StandaloneView } from './generated/StandaloneView';
import type { StandaloneExportRequest } from './generated/StandaloneExportRequest';
import type { StandaloneBootRequest } from './generated/StandaloneBootRequest';
import type { BootRunRequest } from './generated/BootRunRequest';
import type { ExportRequest } from './generated/ExportRequest';
import type { ExportResponse } from './generated/ExportResponse';
import type { ExportPreview } from './generated/ExportPreview';
import type { MigrationApplyRequest } from './generated/MigrationApplyRequest';
import type { MigrationResponse } from './generated/MigrationResponse';
import type { PublishTokenRequest } from './generated/PublishTokenRequest';
import type { PublishDryRunRequest } from './generated/PublishDryRunRequest';
import type { PublishUploadRequest } from './generated/PublishUploadRequest';
import type { PublishScreenshotRequest } from './generated/PublishScreenshotRequest';
import type { PublishResponse } from './generated/PublishResponse';
import type { ShareExportRequest } from './generated/ShareExportRequest';
import type { ShareExportResponse } from './generated/ShareExportResponse';
import type { TemplateApplyRequest } from './generated/TemplateApplyRequest';
import type { TemplateApplyResponse } from './generated/TemplateApplyResponse';
import type { PerfReportResponse } from './generated/PerfReportResponse';
import type { GameTestReportResponse } from './generated/GameTestReportResponse';
import type { CrashAnalyzeRequest } from './generated/CrashAnalyzeRequest';
import type { CrashResponse } from './generated/CrashResponse';
import type { PlaytestRequest } from './generated/PlaytestRequest';
import type { PlaytestResponse } from './generated/PlaytestResponse';
import type { CrashBundleExportRequest } from './generated/CrashBundleExportRequest';
import type { CrashBundleExportResponse } from './generated/CrashBundleExportResponse';
import type { GenerateTextureRequest } from './generated/GenerateTextureRequest';
import type { LootSimRequest } from './generated/LootSimRequest';
import type { LootSimResponse } from './generated/LootSimResponse';
import type { LangPreviewResponse } from './generated/LangPreviewResponse';
import type { DiagnoseJavaRequest } from './generated/DiagnoseJavaRequest';
import type { DiagnoseJavaResponse } from './generated/DiagnoseJavaResponse';
import type { SearchResponse } from './generated/SearchResponse';
import type { TransactionLabels } from './generated/TransactionLabels';
import type { Actor } from './generated/Actor';

type TauriInvoke = (cmd: string, args: Record<string, unknown>) => Promise<unknown>;

function tauriInvoke(): TauriInvoke | null {
  const w = window as unknown as {
    __TAURI_INTERNALS__?: { invoke?: TauriInvoke };
  };
  return w.__TAURI_INTERNALS__?.invoke ?? null;
}

async function request<T>(method: 'GET' | 'POST', path: string, body?: unknown): Promise<T> {
  const rawBody = body === undefined ? '' : JSON.stringify(body);
  const invoke = tauriInvoke();
  if (invoke) {
    const raw = await invoke('bridge_request', { method, path, body: rawBody });
    return JSON.parse(String(raw)) as T;
  }
  const res = await fetch(`/api${path}`, {
    method,
    headers: method === 'POST' ? { 'Content-Type': 'application/json' } : undefined,
    body: method === 'POST' ? rawBody : undefined
  });
  const text = await res.text();
  if (!text) throw new Error(`empty response ${res.status}`);
  const parsed = JSON.parse(text);
  if (!res.ok && parsed && typeof parsed === 'object' && 'error' in parsed) {
    throw new Error(String(parsed.error));
  }
  return parsed as T;
}

export const api = {
  snapshot: () => request<Snapshot>('GET', '/snapshot'),
  command: (
    command: Command,
    actor?: Actor,
    labels?: TransactionLabels
  ) =>
    request<ActionResponse>('POST', '/command', {
      command,
      actor: actor ?? null,
      labels: labels ?? null
    }),
  transaction: (req: TransactionRequest) => request<ActionResponse>('POST', '/transaction', req),
  undo: () => request<ActionResponse>('POST', '/undo', {}),
  redo: () => request<ActionResponse>('POST', '/redo', {}),
  suggestId: (name: string, kind: string) =>
    request<SuggestIdResponse>('POST', '/suggest-id', { name, kind }),
  saveProject: () => request<SimpleResponse>('POST', '/project/save', {}),
  loadDemo: () => request<SimpleResponse>('POST', '/demo/load', {}),
  generateTexture: (req: GenerateTextureRequest) =>
    request<ActionResponse>('POST', '/texture/generate', req),
  simulateLoot: (req: LootSimRequest) => request<LootSimResponse>('POST', '/loot/simulate', req),
  langPreview: (word: string, count: number) =>
    request<LangPreviewResponse>('POST', '/lang/preview', { word, count }),
  diagnoseJava: (req: DiagnoseJavaRequest) =>
    request<DiagnoseJavaResponse>('POST', '/java/diagnose', req),
  search: (query: string, kind?: string) =>
    request<SearchResponse>('POST', '/search', { query, kind: kind ?? null }),
  exportPreview: () => request<ExportPreview>('GET', '/export/preview'),
  exportProject: (req: ExportRequest) => request<ExportResponse>('POST', '/export', req),
  migrationApply: (req: MigrationApplyRequest) => request<MigrationResponse>('POST', '/migration/apply', req),
  migrationRestore: () => request<MigrationResponse>('POST', '/migration/restore', {}),
  publishToken: (req: PublishTokenRequest) => request<PublishResponse>('POST', '/publish/token', req),
  publishDryRun: (req: PublishDryRunRequest) => request<PublishResponse>('POST', '/publish/dry-run', req),
  publishUpload: (req: PublishUploadRequest) => request<PublishResponse>('POST', '/publish/upload', req),
  publishScreenshot: (req: PublishScreenshotRequest) => request<PublishResponse>('POST', '/publish/screenshot', req),
  shareExport: (req: ShareExportRequest) => request<ShareExportResponse>('POST', '/share/export', req),
  templateApply: (req: TemplateApplyRequest) => request<TemplateApplyResponse>('POST', '/templates/apply', req),
  perfReport: () => request<PerfReportResponse>('GET', '/perf/report'),
  gametestReport: () => request<GameTestReportResponse>('GET', '/gametest/report'),
  crashAnalyze: (req: CrashAnalyzeRequest) => request<CrashResponse>('POST', '/crash/analyze', req),
  crashExportBundle: (req: CrashBundleExportRequest) => request<CrashBundleExportResponse>('POST', '/crash/export', req),
  playtestRun: (req: PlaytestRequest) => request<PlaytestResponse>('POST', '/playtest/run', req),
  agentSetKey: (req: AgentKeyRequest) => request<AgentKeyResponse>('POST', '/agent/key', req),
  agentClearKey: () => request<AgentKeyResponse>('POST', '/agent/key/clear', {}),
  agentRun: (req: AgentRunRequest) => request<AgentRunResponse>('POST', '/agent/run', req),
  agentFixLoop: (req: AgentFixLoopRequest) => request<AgentFixLoopResponse>('POST', '/agent/fix-loop', req),
  importAnalyze: (req: ImportAnalyzeRequest) => request<ImportAnalyzeResponse>('POST', '/import/analyze', req),
  standalonePreview: () => request<StandaloneView>('GET', '/standalone/preview'),
  standaloneExport: (req: StandaloneExportRequest) => request<SimpleResponse>('POST', '/standalone/export', req),
  standaloneBoot: (req: StandaloneBootRequest) => request<SimpleResponse>('POST', '/standalone/boot', req),
  agentDemo: () => request<AgentRunResponse>('POST', '/agent/demo', {}),
  agentConfirm: () => request<AgentRunResponse>('POST', '/agent/confirm', {}),
  agentReject: () => request<AgentRunResponse>('POST', '/agent/reject', {}),
  agentStop: () => request<AgentRunResponse>('POST', '/agent/stop', {}),
  bootTest: (req: BootRunRequest) => request<SimpleResponse>('POST', '/boot/run', req),
  health: () =>
    request<{ ok: boolean; app: string; target: string; irVersion: number }>('GET', '/health')
};
