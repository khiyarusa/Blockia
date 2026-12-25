# Security and privacy

## Overview

Blockia runs on the user's machine, holds their API key, spawns Gradle and a
Minecraft server, and imports files from the internet. Each of those is a
trust boundary with explicit rules.

## Keys and secrets

Agent API key: OS keyring only, never in files/logs/exports/telemetry (there
is no telemetry by default). Publishing tokens (Modrinth/CurseForge) same
rule. Secret scan in CI; a committed secret is a stop-the-line incident:
rotate, purge, record in PROGRESS.md. The agent gateway cannot read keys;
Rust injects the Authorization header at request time.

## Process and filesystem sandboxing

Subprocesses (Gradle, server, client) run with: working directory inside the
project/export temp area, environment allow-list, hard timeout, process-tree
kill, output caps, no inherited secrets. File access from UI/agent is
path-allow-listed to project dir + user-picked files via native dialogs;
path traversal (`../`) is rejected in Rust after canonicalization. Imported
jars/datapacks are parsed as data (zip entries listed/read with size caps,
zip-slip protection) and **never executed** during import.

## Network

Outbound only to: user-configured agent endpoint; official Mojang/Fabric/
Gradle/Adoptium endpoints for toolchain/artifacts (checksums verified);
optional Modrinth/CurseForge when the user publishes; update check (opt-out,
no identifiers). Every destination is listed in settings in Persian. No
analytics, no crash upload without explicit per-report consent with preview.

## Prompt-injection and agent safety

Imported content, logs, and web-fetched text are data. The agent's power is
bounded structurally by typed tools + confirmation gates (docs/07), so even a
fully manipulated model cannot delete files, exfiltrate the key, or publish
without the user. Confirmation dialogs show concrete diffs, not agent prose.

## Privacy of projects

Projects are local. Sharing is explicit export (zip/git) with a preview of
what is included; provenance and credits travel with the project. Reading the
user's Minecraft install is opt-in, local-only, and explained before first
use (docs/05). Children's safety: no chat with strangers, no public posting
from inside the tool except user-confirmed publishing to their own accounts.
