// Lazy-loaded CodeMirror 6 wrapper for the direct Java editor. This module is
// only imported dynamically by DirectJavaPanel so CodeMirror stays out of the
// startup bundle.
import { EditorState, StateEffect, StateField } from '@codemirror/state';
import { Decoration, EditorView, lineNumbers, highlightActiveLine, keymap } from '@codemirror/view';
import type { DecorationSet } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { java } from '@codemirror/lang-java';

export interface JavaEditorHandle {
  getSource(): string;
  setSource(source: string): void;
  setDiagnosticLines(lines: number[]): void;
  focus(): void;
  destroy(): void;
}

const setErrors = StateEffect.define<number[]>();
const errorField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(deco, tr) {
    let next = deco.map(tr.changes);
    for (const effect of tr.effects) {
      if (effect.is(setErrors)) {
        const marks = [];
        for (const lineNo of effect.value) {
          if (lineNo < 1 || lineNo > tr.state.doc.lines) continue;
          const line = tr.state.doc.line(lineNo);
          marks.push(Decoration.line({ class: 'cm-blockia-error' }).range(line.from));
        }
        next = Decoration.set(marks, true);
      }
    }
    return next;
  },
  provide: (f) => EditorView.decorations.from(f)
});

const theme = EditorView.theme({
  '&': {
    height: '100%',
    minHeight: '220px',
    fontSize: '12px',
    backgroundColor: 'rgba(8, 6, 14, 0.72)',
    color: '#e8e2f4',
    borderRadius: '10px',
    border: '1px solid var(--border)'
  },
  '.cm-content': {
    fontFamily: 'ui-monospace, SFMono-Regular, Menlo, monospace',
    padding: '8px',
    whiteSpace: 'pre-wrap',
    overflowWrap: 'anywhere'
  },
  '.cm-line': { whiteSpace: 'pre-wrap', overflowWrap: 'anywhere', wordBreak: 'break-word' },
  '.cm-gutters': {
    backgroundColor: 'rgba(255,255,255,0.035)',
    color: 'var(--muted)',
    border: 'none',
    borderRadius: '10px 0 0 10px'
  },
  '.cm-activeLine': { backgroundColor: 'rgba(156, 123, 255, 0.12)' },
  '.cm-blockia-error': { backgroundColor: 'rgba(255, 107, 107, 0.22)', borderBottom: '1px solid #ff8e8e' },
  '&.cm-focused': { outline: 'none', borderColor: 'rgba(156, 123, 255, 0.55)' }
});

export async function mountJavaEditor(
  parent: HTMLElement,
  initial: string,
  onChange: (source: string) => void
): Promise<JavaEditorHandle> {
  const updateListener = EditorView.updateListener.of((update) => {
    if (update.docChanged) {
      onChange(update.state.doc.toString());
    }
  });
  const view = new EditorView({
    parent,
    state: EditorState.create({
      doc: initial,
      extensions: [
        lineNumbers(),
        highlightActiveLine(),
        history(),
        keymap.of([...defaultKeymap, ...historyKeymap]),
        java(),
        errorField,
        theme,
        updateListener
      ]
    })
  });
  const handle: JavaEditorHandle = {
    getSource: () => view.state.doc.toString(),
    setSource(source: string) {
      view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: source } });
    },
    setDiagnosticLines(lines: number[]) {
      view.dispatch({ effects: setErrors.of(lines) });
    },
    focus: () => view.focus(),
    destroy: () => view.destroy()
  };
  const w = window as unknown as { __blockiaJavaEditor?: JavaEditorHandle };
  w.__blockiaJavaEditor = handle;
  return handle;
}
