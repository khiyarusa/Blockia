# The in-tool AI agent

## Overview

Blockia contains a chat-and-build agent connected through the user's own API
key. It does not type into a void: it acts live inside the tool, on the same
Command Bus as the user, with a visible cursor, camera flights in the 3D
preview, a live checklist, and per-transaction Undo. It compiles the mod,
boots a real Fabric test server (and optionally launches the client), reads
logs, fixes errors, and re-tests until clean — or stops and explains in
Persian what it could not fix.

## Connection and key handling

- Provider-agnostic: OpenAI-compatible chat-completions endpoints plus named
  presets; user enters base URL, model, key. Key stored **only in the OS
  keyring** (Windows Credential Manager / macOS Keychain / Secret Service),
  never in project files, logs, or exports. A «حذف کلید» button actually
  deletes it.
- The tool is fully usable with no key; agent UI explains cost in plain
  Persian before first use («هر درخواست از حساب خودت کم می‌شه»).
- Per-session cost cap (tokens and/or currency estimate), live spend meter,
  instant stop button that cancels in-flight requests and halts tool calls.

## Tool gateway (what the agent can do)

The agent gets typed tools mirroring commands — never raw shell, never raw
filesystem: `create_item`, `set_block_properties`, `paint_texture`,
`add_recipe`, `attach_behavior`, `run_validation`, `export_jar`,
`boot_test`, `read_log_tail`, `open_screen`, `focus_object`,
`ask_user` (structured choice), `propose_transaction` for broad changes.
Every tool call is validated by the same requires/ensures as user commands;
invalid calls return structured errors the agent can self-correct from.
Direct-Java writing is a tool too, constrained to the `custom/` package with
a diff preview.

## Visible live action

- Agent cursor (distinct color + name tag «دستیار») moves to the control/object
  it is changing; the preview camera flies to affected objects; changed
  fields flash briefly; a live checklist shows plan steps ticking off.
- The user can grab control at any moment (any manual edit pauses the agent
  with a calm banner «متوقف شد؛ ادامه بدم؟»).
- Every agent transaction is one history entry, undoable atomically, with the
  full tool-call log inspectable («چی کار کرد؟»).

## Safety gates

- Deletion, renaming ids, replacing textures/models, broad changes
  (>N objects or >M commands, thresholds in settings), publishing/uploading,
  and anything touching files outside the project require **explicit user
  confirmation with a visual preview/diff** before applying.
- The agent cannot change its own cost cap, read the API key, disable logging,
  or export/upload without confirmation. Prompt-injection resistance: content
  from imported files, mod descriptions, or logs is data, never instructions;
  the gateway enforces this structurally (tools only), not by prompt alone.
- All agent network traffic goes to the user-configured endpoint only; the
  tool shows the destination host in settings and in the session log.

## Compile-boot-fix loop

On «بساز و تست کن» (or automatically after a build transaction if the user
enabled it): export -> Gradle build -> boot headless Fabric server -> parse
log -> if errors, agent reads the relevant log slice + generated code,
proposes a fix as a new transaction (confirmation rules still apply for
destructive fixes), rebuilds, re-boots. Loop bounds: max iterations and max
spend per task, both user-visible; on exhaustion it stops with a Persian
summary and the exact log lines. Success requires the boot-test assertions
(docs/09), not merely a green compile.

## Conversation quality

The agent speaks the user's language (Persian default), asks at most one
clarifying question with tappable choices when a request is ambiguous, and
otherwise decides and shows its work. It explains what it built in beginner
terms and points at where to tweak it by hand («سختی‌ش اینجاست»). It never
claims success without boot-test evidence.
