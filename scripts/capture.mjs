#!/usr/bin/env node
// Visual QA + screenshot capture for Blockia (docs/02 checklist).
// Spawns the Rust devserver against the built frontend, drives real screens,
// saves PNGs to screenshots/ and writes screenshots/visual-report.json.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const outDir = resolve(root, 'screenshots');
mkdirSync(outDir, { recursive: true });

const scenarios = [
  { name: 'stage03-empty-1280x800', width: 1280, height: 800, demo: false, screen: 'objects' },
  { name: 'stage03-empty-1024x640', width: 1024, height: 640, demo: false, screen: 'objects' },
  { name: 'stage03-objects-1280x800', width: 1280, height: 800, demo: true, screen: 'objects', select: 'firecraft:ember_shard' },
  { name: 'stage03-objects-1024x640', width: 1024, height: 640, demo: true, screen: 'objects', select: 'firecraft:ember_shard' },
  {
    name: 'stage03-history-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'history',
    select: 'firecraft:ember_shard',
    commands: [{ cmd: 'SetItemField', uuid: '11111111-1111-4111-8111-111111111111', update: { field: 'glint', value: false } }]
  },
  { name: 'stage03-history-1024x640', width: 1024, height: 640, demo: true, screen: 'history', select: 'firecraft:ember_shard' },
  { name: 'stage03-settings-1280x800', width: 1280, height: 800, demo: true, screen: 'settings' },
  { name: 'stage03-settings-1024x640', width: 1024, height: 640, demo: true, screen: 'settings' },
  { name: 'stage04-item-1280x800', width: 1280, height: 800, demo: true, screen: 'objects', select: 'firecraft:ember_shard' },
  { name: 'stage04-item-1024x640', width: 1024, height: 640, demo: true, screen: 'objects', select: 'firecraft:ember_shard' },
  { name: 'stage04-block-1280x800', width: 1280, height: 800, demo: true, screen: 'objects', select: 'firecraft:ember_block' },
  { name: 'stage04-block-1024x640', width: 1024, height: 640, demo: true, screen: 'objects', select: 'firecraft:ember_block' },
  { name: 'stage04-topview-1280x800', width: 1280, height: 800, demo: true, screen: 'objects', select: 'firecraft:ember_block', camera: 'top' },
  { name: 'stage06-item-1280x800', width: 1280, height: 800, demo: true, screen: 'item', select: 'firecraft:ember_shard' },
  { name: 'stage06-item-1024x640', width: 1024, height: 640, demo: true, screen: 'item', select: 'firecraft:ember_shard' },
  {
    name: 'stage06-handheld-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'item',
    select: 'firecraft:ember_shard',
    actions: [{ click: '[data-testid="view-handheld"]' }]
  },
  {
    name: 'stage06-create-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'item',
    select: 'firecraft:ember_shard',
    actions: [
      { click: '[data-testid="new-item"]' },
      { fill: '[data-testid="new-item-fa"]', value: 'شمشیر آتشین' },
      { fill: '[data-testid="new-item-en"]', value: 'Fire Sword' },
      { wait: 420 }
    ]
  },
  { name: 'stage07-block-1280x800', width: 1280, height: 800, demo: true, screen: 'block', select: 'firecraft:ember_block' },
  { name: 'stage07-block-1024x640', width: 1024, height: 640, demo: true, screen: 'block', select: 'firecraft:ember_block' },
  {
    name: 'stage07-light-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'block',
    select: 'firecraft:ember_block',
    commands: [
      { cmd: 'SetBlockField', uuid: '22222222-2222-4222-8222-222222222222', update: { field: 'light', value: 15 } },
      { cmd: 'SetBlockField', uuid: '22222222-2222-4222-8222-222222222222', update: { field: 'hardness', value: 8 } }
    ]
  },
  {
    name: 'stage07-advanced-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'block',
    select: 'firecraft:ember_block',
    actions: [{ click: '[data-testid="block-advanced"]' }]
  },
  { name: 'stage08-recipe-1280x800', width: 1280, height: 800, demo: true, screen: 'recipe', select: 'firecraft:ember_block_from_shards' },
  { name: 'stage08-recipe-1024x640', width: 1024, height: 640, demo: true, screen: 'recipe', select: 'firecraft:ember_block_from_shards' },
  { name: 'stage08-export-1280x800', width: 1280, height: 800, demo: true, screen: 'export' },
  { name: 'stage08-export-1024x640', width: 1024, height: 640, demo: true, screen: 'export' },
  {
    name: 'stage09-agent-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'agent',
    select: 'firecraft:ember_block',
    actions: [{ click: '[data-testid="agent-demo"]' }, { wait: 1000 }]
  },
  {
    name: 'stage09-agent-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'agent',
    select: 'firecraft:ember_block',
    actions: [{ click: '[data-testid="agent-demo"]' }, { wait: 1000 }]
  },
  {
    name: 'stage10-validation-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'validation',
    select: 'firecraft:ember_block',
    commands: [
      { cmd: 'SetBlockField', uuid: '22222222-2222-4222-8222-222222222222', update: { field: 'hardness', value: 40 } },
      { cmd: 'SetBlockField', uuid: '22222222-2222-4222-8222-222222222222', update: { field: 'mapColor', value: 'weirdcolor' } }
    ]
  },
  {
    name: 'stage10-validation-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'validation',
    select: 'firecraft:ember_block',
    commands: [
      { cmd: 'SetBlockField', uuid: '22222222-2222-4222-8222-222222222222', update: { field: 'hardness', value: 40 } },
      { cmd: 'SetBlockField', uuid: '22222222-2222-4222-8222-222222222222', update: { field: 'mapColor', value: 'weirdcolor' } }
    ]
  },
  {
    name: 'stage11-food-1280x800',
    width: 1280,
    height: 800,
    food: true,
    screen: 'item',
    select: 'firekitchen:ember_stew',
    actions: [{ click: '[data-testid="food-advanced"]' }, { wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="food-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage11-food-1024x640',
    width: 1024,
    height: 640,
    food: true,
    screen: 'item',
    select: 'firekitchen:ember_stew',
    actions: [{ click: '[data-testid="food-advanced"]' }, { wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="food-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage12-tools-1280x800',
    width: 1280,
    height: 800,
    tools: true,
    screen: 'item',
    select: 'fireforge:ember_pickaxe',
    eval: () => {
      const el = document.querySelector('[data-testid="tool-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage12-tools-1024x640',
    width: 1024,
    height: 640,
    tools: true,
    screen: 'item',
    select: 'fireforge:ember_pickaxe',
    eval: () => {
      const el = document.querySelector('[data-testid="tool-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage13-armor-1280x800',
    width: 1280,
    height: 800,
    armor: true,
    screen: 'armor',
    select: 'fireguard:ember_armor',
    eval: () => {
      const el = document.querySelector('.uv-card');
      if (el) el.scrollIntoView({ block: 'center' });
    }
  },
  {
    name: 'stage13-armor-1024x640',
    width: 1024,
    height: 640,
    armor: true,
    screen: 'armor',
    select: 'fireguard:ember_armor',
    eval: () => {
      const el = document.querySelector('.uv-card');
      if (el) el.scrollIntoView({ block: 'center' });
    }
  },
  {
    name: 'stage14-family-1280x800',
    width: 1280,
    height: 800,
    family: true,
    screen: 'block',
    select: 'firecraft:ember_block',
    eval: () => {
      const el = document.querySelector('[data-testid="family-section"]');
      if (el) el.scrollIntoView({ block: 'center' });
    }
  },
  {
    name: 'stage14-family-1024x640',
    width: 1024,
    height: 640,
    family: true,
    screen: 'block',
    select: 'firecraft:ember_block',
    eval: () => {
      const el = document.querySelector('[data-testid="family-section"]');
      if (el) el.scrollIntoView({ block: 'center' });
    }
  },
  {
    name: 'stage15-model-1280x800',
    width: 1280,
    height: 800,
    model: true,
    screen: 'model',
    select: 'firecraft:ember_lantern_model',
    eval: () => {
      const el = document.querySelector('[data-testid="model-atlas"]');
      if (el) el.scrollIntoView({ block: 'center' });
    }
  },
  {
    name: 'stage15-model-1024x640',
    width: 1024,
    height: 640,
    model: true,
    screen: 'model',
    select: 'firecraft:ember_lantern_model',
    eval: () => {
      const el = document.querySelector('[data-testid="model-atlas"]');
      if (el) el.scrollIntoView({ block: 'center' });
    }
  },
  {
    name: 'stage16-loot-1280x800',
    width: 1280,
    height: 800,
    loot: true,
    screen: 'loot',
    select: 'firecraft:ember_block_loot',
    actions: [{ click: '[data-testid="loot-simulate"]' }, { wait: 500 }],
    eval: () => {
      const el = document.querySelector('.pool-card');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage16-loot-1024x640',
    width: 1024,
    height: 640,
    loot: true,
    screen: 'loot',
    select: 'firecraft:ember_block_loot',
    actions: [{ click: '[data-testid="loot-simulate"]' }, { wait: 500 }],
    eval: () => {
      const el = document.querySelector('.pool-card');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage17-tags-1280x800',
    width: 1280,
    height: 800,
    tags: true,
    screen: 'tags',
    select: 'firecraft:ember_supplies',
    eval: () => {
      const el = document.querySelector('.replace-card');
      if (el) el.scrollIntoView({ block: 'center' });
    }
  },
  {
    name: 'stage17-tags-1024x640',
    width: 1024,
    height: 640,
    tags: true,
    screen: 'tags',
    select: 'firecraft:ember_supplies',
    eval: () => {
      const el = document.querySelector('.replace-card');
      if (el) el.scrollIntoView({ block: 'center' });
    }
  },
  { name: 'stage05-painter-1280x800', width: 1280, height: 800, demo: true, screen: 'painter', select: 'firecraft:ember_shard' },
  { name: 'stage05-painter-1024x640', width: 1024, height: 640, demo: true, screen: 'painter', select: 'firecraft:ember_shard' },
  {
    name: 'stage05-planks-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'painter',
    select: 'firecraft:ember_shard',
    commands: [
      {
        cmd: 'GenerateTexture',
        uuid: '33333333-3333-4333-8333-333333333333',
        generator: 'planks',
        seed: 7,
        palette: ['#2b1a10', '#4a2c18', '#6f4324', '#94603a', '#c08a58']
      }
    ]
  },
  {
    name: 'stage05-leaves-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'painter',
    select: 'firecraft:ember_shard',
    commands: [
      {
        cmd: 'GenerateTexture',
        uuid: '33333333-3333-4333-8333-333333333333',
        generator: 'leaves',
        seed: 11,
        palette: ['#102419', '#1c4429', '#2f6b3a', '#4f9451', '#9acb75']
      }
    ]
  },
  {
    name: 'stage18-language-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'language',
    select: 'firecraft:ember_shard',
    actions: [{ wait: 350 }]
  },
  {
    name: 'stage18-language-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'language',
    select: 'firecraft:ember_shard',
    actions: [{ wait: 350 }]
  },
  {
    name: 'stage19-tabs-1280x800',
    width: 1280,
    height: 800,
    tabs: true,
    screen: 'tabs',
    select: 'firecraft:ember_tab',
    actions: [{ wait: 350 }]
  },
  {
    name: 'stage19-tabs-1024x640',
    width: 1024,
    height: 640,
    tabs: true,
    screen: 'tabs',
    select: 'firecraft:ember_tab',
    actions: [{ wait: 350 }]
  },
  {
    name: 'stage20-mob-1280x800',
    width: 1280,
    height: 800,
    mob: true,
    screen: 'mobs',
    select: 'firecraft:ember_golem',
    actions: [{ wait: 350 }]
  },
  {
    name: 'stage20-mob-1024x640',
    width: 1024,
    height: 640,
    mob: true,
    screen: 'mobs',
    select: 'firecraft:ember_golem',
    actions: [{ wait: 350 }]
  },
  {
    name: 'stage21-mob-model-1280x800',
    width: 1280,
    height: 800,
    mobModel: true,
    screen: 'model',
    select: 'firecraft:ember_golem_model',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="model-entity-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage21-mob-model-1024x640',
    width: 1024,
    height: 640,
    mobModel: true,
    screen: 'model',
    select: 'firecraft:ember_golem_model',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="model-entity-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage22-animation-1280x800',
    width: 1280,
    height: 800,
    mobModel: true,
    screen: 'model',
    select: 'firecraft:ember_golem_model',
    actions: [{ wait: 350 }, { click: '[data-testid="model-clip-walk"]' }],
    eval: () => {
      const el = document.querySelector('[data-testid="model-animation-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage22-animation-1024x640',
    width: 1024,
    height: 640,
    mobModel: true,
    screen: 'model',
    select: 'firecraft:ember_golem_model',
    actions: [{ wait: 350 }, { click: '[data-testid="model-clip-walk"]' }],
    eval: () => {
      const el = document.querySelector('[data-testid="model-animation-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage23-behavior-1280x800',
    width: 1280,
    height: 800,
    behavior: true,
    screen: 'mobs',
    select: 'firecraft:ember_hound',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="mob-behavior-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage23-behavior-1024x640',
    width: 1024,
    height: 640,
    behavior: true,
    screen: 'mobs',
    select: 'firecraft:ember_hound',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="mob-behavior-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage24-spawn-1280x800',
    width: 1280,
    height: 800,
    spawn: true,
    screen: 'mobs',
    select: 'firecraft:ember_golem',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="mob-spawn-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage24-spawn-1024x640',
    width: 1024,
    height: 640,
    spawn: true,
    screen: 'mobs',
    select: 'firecraft:ember_golem',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="mob-spawn-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage24-spawn-table-1280x800',
    width: 1280,
    height: 800,
    spawn: true,
    screen: 'mobs',
    select: 'firecraft:ember_golem',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="mob-spawn-table-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage24-spawn-table-1024x640',
    width: 1024,
    height: 640,
    spawn: true,
    screen: 'mobs',
    select: 'firecraft:ember_golem',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="mob-spawn-table-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage25-biome-1280x800',
    width: 1280,
    height: 800,
    biome: true,
    screen: 'biomes',
    select: 'firecraft:ember_grove',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="biome-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage25-biome-1024x640',
    width: 1024,
    height: 640,
    biome: true,
    screen: 'biomes',
    select: 'firecraft:ember_grove',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="biome-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage25-biome-colors-1280x800',
    width: 1280,
    height: 800,
    biome: true,
    screen: 'biomes',
    select: 'firecraft:ember_grove',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="biome-colors-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage25-biome-colors-1024x640',
    width: 1024,
    height: 640,
    biome: true,
    screen: 'biomes',
    select: 'firecraft:ember_grove',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="biome-colors-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage26-feature-1280x800',
    width: 1280,
    height: 800,
    worldgen: true,
    screen: 'features',
    select: 'firecraft:ember_ore',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="feature-depth-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage26-feature-1024x640',
    width: 1024,
    height: 640,
    worldgen: true,
    screen: 'features',
    select: 'firecraft:ember_ore',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="feature-depth-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage26-structure-1280x800',
    width: 1280,
    height: 800,
    worldgen: true,
    screen: 'structures',
    select: 'firecraft:ember_ruin',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="structure-template-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage26-structure-1024x640',
    width: 1024,
    height: 640,
    worldgen: true,
    screen: 'structures',
    select: 'firecraft:ember_ruin',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="structure-template-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage27-enchant-1280x800',
    width: 1280,
    height: 800,
    enchant: true,
    screen: 'enchantments',
    select: 'firecraft:ember_touch',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="enchant-cost-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage27-enchant-1024x640',
    width: 1024,
    height: 640,
    enchant: true,
    screen: 'enchantments',
    select: 'firecraft:ember_touch',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="enchant-cost-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage28-effect-1280x800',
    width: 1280,
    height: 800,
    effect: true,
    screen: 'effects',
    select: 'firecraft:ember_warmth',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="effect-modifier-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage28-effect-1024x640',
    width: 1024,
    height: 640,
    effect: true,
    screen: 'effects',
    select: 'firecraft:ember_warmth',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="effect-modifier-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage28-effect-icon-1280x800',
    width: 1280,
    height: 800,
    effect: true,
    screen: 'effects',
    select: 'firecraft:ember_warmth',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="effect-icon-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage28-effect-icon-1024x640',
    width: 1024,
    height: 640,
    effect: true,
    screen: 'effects',
    select: 'firecraft:ember_warmth',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="effect-icon-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage29-particle-1280x800',
    width: 1280,
    height: 800,
    particle: true,
    screen: 'particles',
    select: 'firecraft:ember_sparkle',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="particle-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage29-particle-1024x640',
    width: 1024,
    height: 640,
    particle: true,
    screen: 'particles',
    select: 'firecraft:ember_sparkle',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="particle-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage29-particle-emitter-1280x800',
    width: 1280,
    height: 800,
    particle: true,
    screen: 'particles',
    select: 'firecraft:ember_sparkle',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="particle-emitter-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage29-particle-emitter-1024x640',
    width: 1024,
    height: 640,
    particle: true,
    screen: 'particles',
    select: 'firecraft:ember_sparkle',
    actions: [{ wait: 350 }],
    eval: () => {
      const el = document.querySelector('[data-testid="particle-emitter-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },

  {
    name: 'stage30-sound-1280x800',
    width: 1280,
    height: 800,
    sound: true,
    screen: 'sounds',
    select: 'firecraft:ember_chime',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="sound-waveform-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage30-sound-1024x640',
    width: 1024,
    height: 640,
    sound: true,
    screen: 'sounds',
    select: 'firecraft:ember_chime',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="sound-waveform-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage30-sound-wiring-1280x800',
    width: 1280,
    height: 800,
    sound: true,
    screen: 'sounds',
    select: 'firecraft:ember_whoosh',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="sound-wiring-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage30-sound-wiring-1024x640',
    width: 1024,
    height: 640,
    sound: true,
    screen: 'sounds',
    select: 'firecraft:ember_whoosh',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="sound-wiring-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage31-gui-1280x800',
    width: 1280,
    height: 800,
    gui: true,
    screen: 'guis',
    select: 'firecraft:ember_chest',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="gui-canvas-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage31-gui-1024x640',
    width: 1024,
    height: 640,
    gui: true,
    screen: 'guis',
    select: 'firecraft:ember_chest',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="gui-canvas-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage31-gui-rules-1280x800',
    width: 1280,
    height: 800,
    gui: true,
    screen: 'guis',
    select: 'firecraft:ember_chest',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="gui-shift-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage31-gui-rules-1024x640',
    width: 1024,
    height: 640,
    gui: true,
    screen: 'guis',
    select: 'firecraft:ember_chest',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="gui-shift-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage32-machine-1280x800',
    width: 1280,
    height: 800,
    machine: true,
    screen: 'machines',
    select: 'firecraft:ember_furnace',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="machine-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage32-machine-1024x640',
    width: 1024,
    height: 640,
    machine: true,
    screen: 'machines',
    select: 'firecraft:ember_furnace',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="machine-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage32-machine-process-1280x800',
    width: 1280,
    height: 800,
    machine: true,
    screen: 'machines',
    select: 'firecraft:ember_furnace',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="machine-process-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage32-machine-process-1024x640',
    width: 1024,
    height: 640,
    machine: true,
    screen: 'machines',
    select: 'firecraft:ember_furnace',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="machine-process-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage33-crop-1280x800',
    width: 1280,
    height: 800,
    crop: true,
    screen: 'crops',
    select: 'firecraft:ember_crop',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="crop-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage33-crop-1024x640',
    width: 1024,
    height: 640,
    crop: true,
    screen: 'crops',
    select: 'firecraft:ember_crop',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="crop-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage33-crop-stages-1280x800',
    width: 1280,
    height: 800,
    crop: true,
    screen: 'crops',
    select: 'firecraft:ember_crop',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="crop-drops-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage33-crop-stages-1024x640',
    width: 1024,
    height: 640,
    crop: true,
    screen: 'crops',
    select: 'firecraft:ember_crop',
    actions: [{ wait: 450 }],
    eval: () => {
      const el = document.querySelector('[data-testid="crop-drops-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage34-fluid-1280x800',
    width: 1280,
    height: 800,
    fluid: true,
    screen: 'fluids',
    select: 'firecraft:ember_fluid',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="fluid-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage34-fluid-1024x640',
    width: 1024,
    height: 640,
    fluid: true,
    screen: 'fluids',
    select: 'firecraft:ember_fluid',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="fluid-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage34-fluid-flow-1280x800',
    width: 1280,
    height: 800,
    fluid: true,
    screen: 'fluids',
    select: 'firecraft:ember_fluid',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="fluid-limits"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage34-fluid-flow-1024x640',
    width: 1024,
    height: 640,
    fluid: true,
    screen: 'fluids',
    select: 'firecraft:ember_fluid',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="fluid-limits"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage35-command-1280x800',
    width: 1280,
    height: 800,
    command: true,
    screen: 'commands',
    select: 'firecraft:ember_cmd',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="command-completion-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage35-command-1024x640',
    width: 1024,
    height: 640,
    command: true,
    screen: 'commands',
    select: 'firecraft:ember_cmd',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="command-completion-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage35-command-branches-1280x800',
    width: 1280,
    height: 800,
    command: true,
    screen: 'commands',
    select: 'firecraft:ember_cmd',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="command-branches-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage35-command-branches-1024x640',
    width: 1024,
    height: 640,
    command: true,
    screen: 'commands',
    select: 'firecraft:ember_cmd',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="command-branches-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage36-advancement-1280x800',
    width: 1280,
    height: 800,
    advancement: true,
    screen: 'advancements',
    select: 'firecraft:ember_root',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="advancement-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage36-advancement-1024x640',
    width: 1024,
    height: 640,
    advancement: true,
    screen: 'advancements',
    select: 'firecraft:ember_root',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="advancement-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage36-advancement-tree-1280x800',
    width: 1280,
    height: 800,
    advancement: true,
    screen: 'advancements',
    select: 'firecraft:ember_root',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="advancement-tree-reward-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage36-advancement-tree-1024x640',
    width: 1024,
    height: 640,
    advancement: true,
    screen: 'advancements',
    select: 'firecraft:ember_root',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="advancement-tree-reward-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage37-dimension-1280x800',
    width: 1280,
    height: 800,
    dimension: true,
    screen: 'dimensions',
    select: 'firecraft:ember_realm',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="dimension-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage37-dimension-1024x640',
    width: 1024,
    height: 640,
    dimension: true,
    screen: 'dimensions',
    select: 'firecraft:ember_realm',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="dimension-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage37-dimension-portal-1280x800',
    width: 1280,
    height: 800,
    dimension: true,
    screen: 'dimensions',
    select: 'firecraft:ember_realm',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="dimension-blocks-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage37-dimension-portal-1024x640',
    width: 1024,
    height: 640,
    dimension: true,
    screen: 'dimensions',
    select: 'firecraft:ember_realm',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="dimension-blocks-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage38-config-1280x800',
    width: 1280,
    height: 800,
    config: true,
    screen: 'config',
    select: 'ember_glow',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="config-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage38-config-1024x640',
    width: 1024,
    height: 640,
    config: true,
    screen: 'config',
    select: 'ember_glow',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="config-preview-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage38-config-screen-1280x800',
    width: 1280,
    height: 800,
    config: true,
    screen: 'config',
    select: 'ember_glow',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="config-value-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage38-config-screen-1024x640',
    width: 1024,
    height: 640,
    config: true,
    screen: 'config',
    select: 'ember_glow',
    actions: [{ wait: 550 }],
    eval: () => {
      const el = document.querySelector('[data-testid="config-value-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage39-java-1280x800',
    width: 1280,
    height: 800,
    java: true,
    screen: 'java',
    select: 'EmberHelper',
    actions: [{ wait: 700 }],
    eval: () => {
      const el = document.querySelector('[data-testid="java-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage39-java-1024x640',
    width: 1024,
    height: 640,
    java: true,
    screen: 'java',
    select: 'EmberHelper',
    actions: [{ wait: 700 }],
    eval: () => {
      const el = document.querySelector('[data-testid="java-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage39-java-diagnostics-1280x800',
    width: 1280,
    height: 800,
    java: true,
    screen: 'java',
    select: 'EmberHelper',
    actions: [{ wait: 700 }],
    eval: () => {
      const el = document.querySelector('[data-testid="java-diagnostics-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage39-java-diagnostics-1024x640',
    width: 1024,
    height: 640,
    java: true,
    screen: 'java',
    select: 'EmberHelper',
    actions: [{ wait: 700 }],
    eval: () => {
      const el = document.querySelector('[data-testid="java-diagnostics-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage40-agent-audit-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'agent',
    select: 'firecraft:ember_block',
    actions: [{ click: '[data-testid="agent-demo"]' }, { wait: 1000 }],
    eval: () => {
      const el = document.querySelector('[data-testid="agent-tool-log"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage40-agent-audit-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'agent',
    select: 'firecraft:ember_block',
    actions: [{ click: '[data-testid="agent-demo"]' }, { wait: 1000 }],
    eval: () => {
      const el = document.querySelector('[data-testid="agent-tool-log"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage41-agent-loop-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'agent',
    select: 'firecraft:ember_block',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="agent-fix-loop"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage41-agent-loop-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'agent',
    select: 'firecraft:ember_block',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="agent-fix-loop"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage42-import-1280x800',
    width: 1280,
    height: 800,
    import: true,
    screen: 'imports',
    actions: [{ wait: 400 }],
    eval: () => {
      const el = document.querySelector('[data-testid="import-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage42-import-1024x640',
    width: 1024,
    height: 640,
    import: true,
    screen: 'imports',
    actions: [{ wait: 400 }],
    eval: () => {
      const el = document.querySelector('[data-testid="import-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage43-standalone-1280x800',
    width: 1280,
    height: 800,
    standalone: true,
    screen: 'standalone',
    actions: [{ wait: 600 }],
    eval: () => {
      const el = document.querySelector('[data-testid="standalone-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage43-standalone-1024x640',
    width: 1024,
    height: 640,
    standalone: true,
    screen: 'standalone',
    actions: [{ wait: 600 }],
    eval: () => {
      const el = document.querySelector('[data-testid="standalone-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage44-redstone-1280x800',
    width: 1280,
    height: 800,
    redstone: true,
    screen: 'redstone',
    select: 'firecraft:ember_lever',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="redstone-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage44-redstone-1024x640',
    width: 1024,
    height: 640,
    redstone: true,
    screen: 'redstone',
    select: 'firecraft:ember_lever',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="redstone-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage45-profession-1280x800',
    width: 1280,
    height: 800,
    profession: true,
    screen: 'professions',
    select: 'firecraft:ember_smith',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="profession-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage45-profession-1024x640',
    width: 1024,
    height: 640,
    profession: true,
    screen: 'professions',
    select: 'firecraft:ember_smith',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="profession-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage46-loaders-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'loaders',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="target-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage46-loaders-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'loaders',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="target-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage47-neoforge-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'export',
    actions: [{ click: '[data-testid="export-loader-neoforge"]' }, { wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="export-loader-select"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage47-neoforge-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'export',
    actions: [{ click: '[data-testid="export-loader-neoforge"]' }, { wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="export-loader-select"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage48-migration-1280x800',
    width: 1280,
    height: 800,
    migration: true,
    screen: 'migration',
    select: 'firecraft:ember_block',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="migration-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage48-migration-1024x640',
    width: 1024,
    height: 640,
    migration: true,
    screen: 'migration',
    select: 'firecraft:ember_block',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="migration-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage49-publish-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'publish',
    select: 'firecraft:ember_block',
    actions: [{ click: '[data-testid="publish-dryrun-modrinth"]' }, { wait: 600 }],
    eval: () => {
      const el = document.querySelector('[data-testid="publish-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage49-publish-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'publish',
    select: 'firecraft:ember_block',
    actions: [{ click: '[data-testid="publish-dryrun-modrinth"]' }, { wait: 600 }],
    eval: () => {
      const el = document.querySelector('[data-testid="publish-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage50-share-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'share',
    select: 'firecraft:ember_block',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="share-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage50-share-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'share',
    select: 'firecraft:ember_block',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="share-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage51-perf-1280x800',
    width: 1280,
    height: 800,
    perf: true,
    screen: 'perf',
    actions: [{ wait: 900 }],
    eval: () => {
      const el = document.querySelector('[data-testid="perf-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage51-perf-1024x640',
    width: 1024,
    height: 640,
    perf: true,
    screen: 'perf',
    actions: [{ wait: 900 }],
    eval: () => {
      const el = document.querySelector('[data-testid="perf-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage52-en-objects-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    english: true,
    screen: 'objects',
    select: 'firecraft:ember_shard',
    actions: [{ wait: 400 }],
    eval: () => {
      const el = document.querySelector('.panel-body');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage52-en-objects-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    english: true,
    screen: 'objects',
    select: 'firecraft:ember_shard',
    actions: [{ wait: 400 }],
    eval: () => {
      const el = document.querySelector('.panel-body');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage53-wizard-1280x800',
    width: 1280,
    height: 800,
    wizard: true,
    onboarding: true,
    screen: 'objects',
    actions: [{ wait: 500 }],
    eval: () => {}
  },
  {
    name: 'stage53-wizard-1024x640',
    width: 1024,
    height: 640,
    wizard: true,
    onboarding: true,
    screen: 'objects',
    actions: [{ wait: 500 }],
    eval: () => {}
  },
  {
    name: 'stage53-tutorial-1280x800',
    width: 1280,
    height: 800,
    tutorial: true,
    screen: 'tutorial',
    select: 'firecraft:ember_block',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="tutorial-panel"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage53-tutorial-1024x640',
    width: 1024,
    height: 640,
    tutorial: true,
    screen: 'tutorial',
    select: 'firecraft:ember_block',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="tutorial-panel"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage53-help-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'help',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="help-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage53-help-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'help',
    actions: [{ wait: 500 }],
    eval: () => {
      const el = document.querySelector('[data-testid="help-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage54-gametest-1280x800',
    width: 1280,
    height: 800,
    gametest: true,
    screen: 'gametests',
    select: 'firecraft:ember_furnace',
    actions: [{ wait: 700 }],
    eval: () => {
      const el = document.querySelector('[data-testid="gametest-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage54-gametest-1024x640',
    width: 1024,
    height: 640,
    gametest: true,
    screen: 'gametests',
    select: 'firecraft:ember_furnace',
    actions: [{ wait: 700 }],
    eval: () => {
      const el = document.querySelector('[data-testid="gametest-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage55-crash-1280x800',
    width: 1280,
    height: 800,
    crash: true,
    screen: 'crash',
    select: 'firecraft:ember_block',
    actions: [{ wait: 600 }],
    eval: () => {
      const el = document.querySelector('[data-testid="crash-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage55-crash-1024x640',
    width: 1024,
    height: 640,
    crash: true,
    screen: 'crash',
    select: 'firecraft:ember_block',
    actions: [{ wait: 600 }],
    eval: () => {
      const el = document.querySelector('[data-testid="crash-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage56-playtest-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'playtest',
    select: 'firecraft:ember_block',
    actions: [{ wait: 400 }],
    eval: () => {
      const el = document.querySelector('[data-testid="playtest-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage56-playtest-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'playtest',
    select: 'firecraft:ember_block',
    actions: [{ wait: 400 }],
    eval: () => {
      const el = document.querySelector('[data-testid="playtest-section"]');
      if (el) el.scrollIntoView({ block: 'start' });
    }
  },
  {
    name: 'stage59-final-1280x800',
    width: 1280,
    height: 800,
    demo: true,
    screen: 'objects',
    select: 'firecraft:ember_shard',
    actions: [{ wait: 400 }]
  },
  {
    name: 'stage59-final-1024x640',
    width: 1024,
    height: 640,
    demo: true,
    screen: 'objects',
    select: 'firecraft:ember_shard',
    actions: [{ wait: 400 }]
  }
];

async function startServer(mode, port) {
  const args = ['--port', String(port), '--dist', resolve(root, 'frontend/dist')];
  if (mode === 'demo') args.push('--demo');
  if (mode === 'food') args.push('--food-demo');
  if (mode === 'tools') args.push('--tools-demo');
  if (mode === 'armor') args.push('--armor-demo');
  if (mode === 'family') args.push('--family-demo');
  if (mode === 'model') args.push('--model-demo');
  if (mode === 'loot') args.push('--loot-demo');
  if (mode === 'tags') args.push('--tag-demo');
  if (mode === 'tabs') args.push('--tabs-demo');
  if (mode === 'mob') args.push('--mob-demo');
  if (mode === 'mob-model') args.push('--mob-model-demo');
  if (mode === 'behavior') args.push('--behavior-demo');
  if (mode === 'spawn') args.push('--spawn-demo');
  if (mode === 'biome') args.push('--biome-demo');
  if (mode === 'worldgen') args.push('--worldgen-demo');
  if (mode === 'enchant') args.push('--enchant-demo');
  if (mode === 'effect') args.push('--effect-demo');
  if (mode === 'particle') args.push('--particle-demo');
  if (mode === 'sound') args.push('--sound-demo');
  if (mode === 'gui') args.push('--gui-demo');
  if (mode === 'machine') args.push('--machine-demo');
  if (mode === 'crop') args.push('--crop-demo');
  if (mode === 'fluid') args.push('--fluid-demo');
  if (mode === 'command') args.push('--command-demo');
  if (mode === 'advancement') args.push('--advancement-demo');
  if (mode === 'dimension') args.push('--dimension-demo');
  if (mode === 'import') args.push('--import-demo');
  if (mode === 'standalone') args.push('--standalone-demo');
  if (mode === 'redstone') args.push('--redstone-demo');
  if (mode === 'profession') args.push('--profession-demo');
  if (mode === 'migration') args.push('--migration-demo');
  if (mode === 'perf') args.push('--perf-demo');
  if (mode === 'tutorial') args.push('--tutorial-demo');
  if (mode === 'gametest') args.push('--gametest-demo');
  if (mode === 'crash') args.push('--crash-demo');
  if (mode === 'config') args.push('--config-demo');
  if (mode === 'java') args.push('--java-demo');
  const proc = spawn(resolve(root, 'target/debug/blockia-devserver'), args, {
    cwd: root,
    stdio: ['ignore', 'pipe', 'pipe']
  });
  let log = '';
  proc.stderr.on('data', (d) => (log += String(d)));
  for (let i = 0; i < 50; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${port}/api/health`);
      if (res.ok) return proc;
    } catch {
      // retry
    }
    await sleep(100);
  }
  proc.kill();
  throw new Error(`devserver did not start: ${log}`);
}

async function evaluateChecks(page) {
  return await page.evaluate(() => {
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const stage = document.querySelector('.preview-stage');
    const rect = stage ? stage.getBoundingClientRect() : null;
    const canvasShare = rect ? (rect.width * rect.height) / (vw * vh) : 0;

    const vertical = [];
    const overflow = [];
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    let node;
    while ((node = walker.nextNode())) {
      const text = (node.textContent || '').trim();
      if (text.length < 4) continue;
      const parent = node.parentElement;
      if (!parent) continue;
      const style = getComputedStyle(parent);
      if (style.display === 'none' || style.visibility === 'hidden' || style.opacity === '0') continue;
      if ((style.writingMode || '').startsWith('vertical')) {
        vertical.push({ text: text.slice(0, 30), reason: 'writing-mode', x: parent.getBoundingClientRect().x });
      }
      const range = document.createRange();
      range.selectNodeContents(node);
      const box = range.getBoundingClientRect();
      if (box.width > 0 && box.height > box.width * 1.8 && box.width < 22) {
        vertical.push({ text: text.slice(0, 30), reason: 'narrow-column', x: box.x, width: box.width, height: box.height });
      }
      if (box.width > 0 && box.right > vw + 2) {
        overflow.push({ text: text.slice(0, 30), right: box.right });
      }
    }
    const emojiMatches = [...document.body.innerText.matchAll(/[\u{1F300}-\u{1FAFF}]/gu)].map((m) => m[0]);
    const bodyText = document.body.innerText;
    return {
      canvasShare: Number(canvasShare.toFixed(4)),
      rtl: document.documentElement.dir === 'rtl' || getComputedStyle(document.body).direction === 'rtl',
      ltr: document.documentElement.dir === 'ltr' || getComputedStyle(document.body).direction === 'ltr',
      fontLoaded: document.fonts.check('13px Vazirmatn'),
      creatorCorner: bodyText.includes('ساختهٔ امین') || bodyText.includes('Built by Amin'),
      verticalText: vertical,
      overflow,
      emojiIcons: emojiMatches,
      title: document.title,
      appName: window.__blockiaApp?.getSnapshot?.()?.appName ?? null,
      screen: document.querySelector('.panel-title')?.textContent?.trim() ?? null
    };
  });
}

async function run() {
  const only = process.argv.slice(2);
  const selected = only.length ? scenarios.filter((s) => only.includes(s.name)) : scenarios;
  if (selected.length === 0) {
    console.error(`no matching scenario: ${only.join(', ')}`);
    process.exit(2);
  }
  const modeOf = (s) => (s.wizard ? 'onboarding' : s.crash ? 'crash' : s.gametest ? 'gametest' : s.tutorial ? 'tutorial' : s.perf ? 'perf' : s.migration ? 'migration' : s.profession ? 'profession' : s.redstone ? 'redstone' : s.standalone ? 'standalone' : s.java ? 'java' : s.config ? 'config' : s.dimension ? 'dimension' : s.advancement ? 'advancement' : s.command ? 'command' : s.fluid ? 'fluid' : s.crop ? 'crop' : s.machine ? 'machine' : s.gui ? 'gui' : s.sound ? 'sound' : s.particle ? 'particle' : s.effect ? 'effect' : s.enchant ? 'enchant' : s.worldgen ? 'worldgen' : s.biome ? 'biome' : s.spawn ? 'spawn' : s.tabs ? 'tabs' : s.behavior ? 'behavior' : s.mobModel ? 'mob-model' : s.mob ? 'mob' : s.tags ? 'tags' : s.loot ? 'loot' : s.model ? 'model' : s.family ? 'family' : s.armor ? 'armor' : s.tools ? 'tools' : s.food ? 'food' : s.demo ? 'demo' : 'empty');
  const modes = [...new Set(selected.map(modeOf))];
  const servers = new Map();
  let port = 4310;
  for (const mode of modes) servers.set(mode, await startServer(mode, port++));
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--disable-background-timer-throttling', '--disable-renderer-backgrounding', '--disable-backgrounding-occluded-windows'] });
  let report = [];
  const reportPath = resolve(outDir, 'visual-report.json');
  if (only.length && existsSync(reportPath)) {
    try {
      const existing = JSON.parse(readFileSync(reportPath, 'utf8'));
      if (Array.isArray(existing)) {
        report = existing.filter((entry) => !only.includes(entry.name));
      }
    } catch {
      // start a fresh report if the previous one is unreadable
    }
  }
  let failed = false;

  for (const sc of selected) {
    const portForMode = 4310 + modes.indexOf(modeOf(sc));
    const context = await browser.newContext({
      viewport: { width: sc.width, height: sc.height },
      deviceScaleFactor: 1,
      locale: 'fa-IR',
      reducedMotion: 'reduce'
    });
    const page = await context.newPage();
    page.on('pageerror', (err) => console.error(`[${sc.name}] pageerror: ${err.message}`));
    page.on('console', (msg) => {
      if (msg.type() === 'error') console.error(`[${sc.name}] console: ${msg.text()}`);
    });
    if (sc.english) await page.addInitScript(() => localStorage.setItem('blockia.locale', 'en'));
    if (!sc.onboarding) await page.addInitScript(() => localStorage.setItem('blockia.onboarded', '1'));
    await page.goto(`http://127.0.0.1:${portForMode}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });

    if (sc.demo && !sc.food && !sc.tools && !sc.armor && !sc.family && !sc.model && !sc.loot && !sc.tags) {
      await page.evaluate(async () => {
        await fetch('/api/demo/load', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{}' });
      });
      await page.reload({ waitUntil: 'networkidle' });
      await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    }

    if (sc.commands?.length) {
      await page.evaluate(async (commands) => {
        for (const command of commands) {
          await fetch('/api/command', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ command, actor: 'user', labels: null })
          });
        }
      }, sc.commands);
      await page.reload({ waitUntil: 'networkidle' });
      await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    }

    if (sc.select) {
      await page.evaluate((id) => window.__blockiaApp.selectByRegistryId(id), sc.select);
    }
    if (sc.screen) {
      await page.evaluate((screen) => window.__blockiaApp.openScreen(screen), sc.screen);
    }
    if (sc.actions) {
      for (const action of sc.actions) {
        if (action.click) await page.locator(action.click).click();
        if (action.fill) await page.locator(action.fill).fill(action.value);
        if (action.wait) await sleep(action.wait);
      }
    }
    if (sc.eval) {
      await page.evaluate(sc.eval);
    }
    if (sc.camera) {
      await page.evaluate((cam) => window.__blockiaPreview.flightTo(cam), sc.camera);
      for (let i = 0; i < 7; i++) {
        await page.screenshot({ type: 'jpeg', quality: 20 });
        await sleep(110);
      }
    }
    await page.waitForTimeout(650);
    const checks = await evaluateChecks(page);
    const name = `${sc.name}.png`;
    await page.screenshot({ path: resolve(outDir, name) });
    const pass =
      checks.canvasShare >= 0.9 &&
      (sc.english ? checks.ltr : checks.rtl) &&
      checks.creatorCorner &&
      checks.verticalText.length === 0 &&
      checks.overflow.length === 0 &&
      checks.emojiIcons.length === 0 &&
      checks.fontLoaded;
    if (!pass) failed = true;
    const entry = { name: sc.name, size: `${sc.width}x${sc.height}`, checks, pass };
    report.push(entry);
    console.log(`${pass ? 'PASS' : 'FAIL'} ${sc.name} canvas=${(checks.canvasShare * 100).toFixed(1)}% vertical=${checks.verticalText.length} overflow=${checks.overflow.length} font=${checks.fontLoaded}`);
    if (!pass) console.log(JSON.stringify(checks, null, 2));
    await context.close();
  }

  await browser.close();
  for (const proc of servers.values()) proc.kill();
  writeFileSync(reportPath, JSON.stringify(report, null, 2) + '\n');
  if (failed) process.exit(1);
}

run().catch((err) => {
  console.error(err);
  process.exit(1);
});
