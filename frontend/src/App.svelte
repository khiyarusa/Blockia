<script lang="ts">
  import { onMount } from 'svelte';
  import './app.css';
  import logoUrl from './assets/brand/logo.svg';
  import Icon from './components/Icon.svelte';
  import ObjectsPanel from './components/ObjectsPanel.svelte';
  import HistoryPanel from './components/HistoryPanel.svelte';
  import SettingsPanel from './components/SettingsPanel.svelte';
  import ComingSoon from './components/ComingSoon.svelte';
  import PainterPanel from './components/PainterPanel.svelte';
  import ItemPanel from './components/ItemPanel.svelte';
  import BlockPanel from './components/BlockPanel.svelte';
  import RecipePanel from './components/RecipePanel.svelte';
  import ExportPanel from './components/ExportPanel.svelte';
  import AgentPanel from './components/AgentPanel.svelte';
  import ValidationPanel from './components/ValidationPanel.svelte';
  import PixelSwatch from './components/PixelSwatch.svelte';
  import Preview3D from './components/Preview3D.svelte';
  import HungerBar from './components/HungerBar.svelte';
  import ArmorPanel from './components/ArmorPanel.svelte';
  import ModelPanel from './components/ModelPanel.svelte';
  import LootPanel from './components/LootPanel.svelte';
  import TagPanel from './components/TagPanel.svelte';
  import LanguagePanel from './components/LanguagePanel.svelte';
  import CreativeTabsPanel from './components/CreativeTabsPanel.svelte';
  import MobPanel from './components/MobPanel.svelte';
  import BiomePanel from './components/BiomePanel.svelte';
  import FeaturePanel from './components/FeaturePanel.svelte';
  import StructurePanel from './components/StructurePanel.svelte';
  import EnchantPanel from './components/EnchantPanel.svelte';
  import EffectPanel from './components/EffectPanel.svelte';
  import ParticlePanel from './components/ParticlePanel.svelte';
  import SoundPanel from './components/SoundPanel.svelte';
  import GuiPanel from './components/GuiPanel.svelte';
  import MachinePanel from './components/MachinePanel.svelte';
  import RedstonePanel from './components/RedstonePanel.svelte';
  import ProfessionPanel from './components/ProfessionPanel.svelte';
  import TargetPanel from './components/TargetPanel.svelte';
  import MigrationPanel from './components/MigrationPanel.svelte';
  import PublishPanel from './components/PublishPanel.svelte';
  import SharePanel from './components/SharePanel.svelte';
  import PerfPanel from './components/PerfPanel.svelte';
  import ShortcutsPanel from './components/ShortcutsPanel.svelte';
  import OnboardingWizard from './components/OnboardingWizard.svelte';
  import TutorialPanel from './components/TutorialPanel.svelte';
  import HelpPanel from './components/HelpPanel.svelte';
  import GametestPanel from './components/GametestPanel.svelte';
  import CrashPanel from './components/CrashPanel.svelte';
  import PlaytestPanel from './components/PlaytestPanel.svelte';
  import CropPanel from './components/CropPanel.svelte';
  import FluidPanel from './components/FluidPanel.svelte';
  import CommandPanel from './components/CommandPanel.svelte';
  import AdvancementPanel from './components/AdvancementPanel.svelte';
  import DimensionPanel from './components/DimensionPanel.svelte';
  import ImportPanel from './components/ImportPanel.svelte';
  import StandalonePanel from './components/StandalonePanel.svelte';
  import ConfigPanel from './components/ConfigPanel.svelte';
  import DirectJavaPanel from './components/DirectJavaPanel.svelte';
  import { app, registryId, type ScreenName } from './lib/state.svelte';
  import { initLocale, i18n, t, toggleLocale } from './lib/i18n.svelte';
  import type { Node, TextureNode, AgentCursor } from './lib/types';

  const rail: { id: ScreenName; icon: string; label: string }[] = [
    { id: 'objects', icon: 'cube', label: 'شیءها' },
    { id: 'painter', icon: 'texture', label: 'بافت‌ها' },
    { id: 'recipe', icon: 'recipe', label: 'دستور ساخت' },
    { id: 'loot', icon: 'loot', label: 'جدول لوت' },
    { id: 'tags', icon: 'tag', label: 'تگ‌ها' },
    { id: 'language', icon: 'book', label: 'زبان و اسم‌ها' },
    { id: 'tabs', icon: 'tabs', label: 'تب کریتیو' },
    { id: 'mobs', icon: 'mob', label: 'موجودها' },
    { id: 'biomes', icon: 'biome', label: 'بایوم‌ها' },
    { id: 'features', icon: 'feature', label: 'سنگ‌ها و گیاه‌ها' },
    { id: 'structures', icon: 'structure', label: 'سازه‌ها' },
    { id: 'enchantments', icon: 'enchant', label: 'طلسم‌ها' },
    { id: 'effects', icon: 'effect', label: 'افکت‌ها' },
    { id: 'particles', icon: 'particle', label: 'ذره‌ها' },
    { id: 'sounds', icon: 'sound', label: 'صداها' },
    { id: 'guis', icon: 'gui', label: 'صفحه‌های رابط' },
    { id: 'machines', icon: 'machine', label: 'ماشین‌ها' },
    { id: 'redstone', icon: 'redstone', label: 'ردستون' },
    { id: 'professions', icon: 'profession', label: 'شغل‌ها و معامله‌ها' },
    { id: 'loaders', icon: 'target', label: 'سازگاری لودرها' },
    { id: 'migration', icon: 'refresh', label: 'مهاجرت نسخه' },
    { id: 'publish', icon: 'upload', label: 'انتشار مود' },
    { id: 'share', icon: 'share', label: 'اشتراک و قالب‌ها' },
    { id: 'perf', icon: 'speed', label: 'کارایی و لینت' },
    { id: 'gametests', icon: 'gametest', label: 'تست درون‌دنیایی' },
    { id: 'crash', icon: 'crash', label: 'تحلیل کرش' },
    { id: 'playtest', icon: 'export', label: 'تست کلاینت' },
    { id: 'crops', icon: 'crop', label: 'گیاه‌ها و کشاورزی' },
    { id: 'fluids', icon: 'fluid', label: 'مایع‌ها' },
    { id: 'commands', icon: 'command', label: 'دستورها' },
    { id: 'advancements', icon: 'advancement', label: 'دستاوردها' },
    { id: 'dimensions', icon: 'dimension', label: 'بعدها' },
    { id: 'imports', icon: 'import', label: 'ورود آرشیو' },
    { id: 'standalone', icon: 'export', label: 'دیتاپک و ریسورس‌پک' },
    { id: 'config', icon: 'config', label: 'تنظیمات' },
    { id: 'java', icon: 'java', label: 'جاوا' },
    { id: 'validation', icon: 'shield', label: 'بررسی پروژه' },
    { id: 'history', icon: 'history', label: 'تاریخچه' },
    { id: 'agent', icon: 'agent', label: 'دستیار' },
    { id: 'export', icon: 'export', label: 'خروجی مود' },
    { id: 'settings', icon: 'settings', label: 'تنظیمات' }
  ];

  const titles: Record<ScreenName, { title: string; icon: string }> = {
    objects: { title: 'شیءهای مود', icon: 'cube' },
    item: { title: 'ساخت آیتم', icon: 'item' },
    armor: { title: 'زره کامل', icon: 'armor' },
    model: { title: 'ویرایش مدل جعبه‌ای', icon: 'model' },
    loot: { title: 'جدول لوت', icon: 'loot' },
    tags: { title: 'تگ‌ها و دیتاپک', icon: 'tag' },
    language: { title: 'زبان و اسم‌ها', icon: 'book' },
    tabs: { title: 'تب کریتیو', icon: 'tabs' },
    mobs: { title: 'موجودها', icon: 'mob' },
    biomes: { title: 'بایوم‌ها و دنیای مود', icon: 'biome' },
    features: { title: 'سنگ‌ها، درخت‌ها و گل‌ها', icon: 'feature' },
    structures: { title: 'سازه‌ها و جای‌گذاری', icon: 'structure' },
    enchantments: { title: 'طلسم‌ها و منحنی هزینه', icon: 'enchant' },
    effects: { title: 'افکت‌ها و معجون‌ها', icon: 'effect' },
    particles: { title: 'ذره‌ها و اتصال‌ها', icon: 'particle' },
    sounds: { title: 'صداها و موسیقی', icon: 'sound' },
    guis: { title: 'صفحه‌های رابط (GUI)', icon: 'gui' },
    machines: { title: 'ماشین‌ها و بلوک‌های موجودیت‌دار', icon: 'machine' },
    redstone: { title: 'قطعه‌های ردستون و سیم‌کشی', icon: 'redstone' },
    professions: { title: 'شغل‌ها، ایستگاه کار و معامله‌ها', icon: 'profession' },
    loaders: { title: 'سازگاری لودرها و ماتریس قابلیت', icon: 'target' },
    migration: { title: 'مهاجرت نسخه و هدف خروجی', icon: 'refresh' },
    publish: { title: 'انتشار در Modrinth و CurseForge', icon: 'upload' },
    share: { title: 'اشتراک‌گذاری پروژه و قالب‌های آماده', icon: 'share' },
    perf: { title: 'کارایی، بودجه‌ها و لینت مود', icon: 'speed' },
    shortcuts: { title: 'میانبرهای صفحه‌کلید', icon: 'keyboard' },
    tutorial: { title: 'آموزش گام‌به‌گام ساخت مود', icon: 'sparkle' },
    help: { title: 'راهنمای داخل برنامه', icon: 'info' },
    gametests: { title: 'تست‌های درون‌دنیایی (GameTest)', icon: 'gametest' },
    crash: { title: 'تحلیل کرش و گزارش مشکل', icon: 'crash' },
    playtest: { title: 'تست کلاینت و دنیای جدا', icon: 'export' },
    crops: { title: 'گیاه‌ها، مراحل رشد و برداشت', icon: 'crop' },
    fluids: { title: 'مایع‌ها، انیمیشن و سطل', icon: 'fluid' },
    commands: { title: 'دستورها، آرگومان‌ها و تکمیل خودکار', icon: 'command' },
    advancements: { title: 'دستاوردها، درخت والد و جایزه‌ها', icon: 'advancement' },
    dimensions: { title: 'بعدها، آسمان، پورتال و تولید زمین', icon: 'dimension' },
    imports: { title: 'ورود آرشیو مود، دیتاپک و ریسورس‌پک', icon: 'import' },
    standalone: { title: 'خروجی دیتاپک و ریسورس‌پک تنها', icon: 'export' },
    config: { title: 'تنظیمات، فایل کانفیگ و صفحهٔ داخل بازی', icon: 'config' },
    java: { title: 'ویرایشگر مستقیم جاوا', icon: 'java' },
    block: { title: 'ساخت بلوک', icon: 'block' },
    painter: { title: 'قلم‌موی بافت', icon: 'texture' },
    recipe: { title: 'دستور ساخت', icon: 'recipe' },
    validation: { title: 'بررسی پروژه', icon: 'shield' },
    history: { title: 'تاریخچه', icon: 'history' },
    export: { title: 'خروجی مود', icon: 'export' },
    agent: { title: 'دستیار', icon: 'agent' },
    settings: { title: 'تنظیمات', icon: 'settings' }
  };

  let paletteOpen = $state(false);
  let paletteQuery = $state('');
  let paletteIndex = $state(0);
  let paletteInput: HTMLInputElement | undefined = $state();
  let mounted = $state(false);
  let agentCursor = $state<AgentCursor | null>(null);
  let showOnboarding = $state(false);

  const paletteActions: { label: string; hint: string; icon: string; run: () => void }[] = [
    { label: 'رفتن به شیءها', hint: 'فهرست آیتم‌ها و بلوک‌ها', icon: 'cube', run: () => app.open('objects') },
    { label: 'ساخت آیتم', hint: 'باز کردن سازندهٔ آیتم تازه', icon: 'item', run: () => app.open('item') },
    { label: 'ساخت بلوک', hint: 'باز کردن سازندهٔ بلوک تازه', icon: 'block', run: () => app.open('block') },
    { label: 'باز کردن قلم‌موی بافت', hint: 'رنگ کردن پیکسل‌ها', icon: 'texture', run: () => app.open('painter') },
    { label: 'رفتن به دستور ساخت', hint: 'جدول ۳ در ۳', icon: 'recipe', run: () => app.open('recipe') },
    { label: 'دیدن تاریخچه', hint: 'برگرداندن و دوباره‌کاری', icon: 'history', run: () => app.open('history') },
    { label: 'تب‌های کریتیو', hint: 'چیدمان آیتم‌ها در تب بازی', icon: 'tabs', run: () => app.open('tabs') },
    { label: 'موجودها', hint: 'ساختن موجود با جان، حمله و تخم اسپاون', icon: 'mob', run: () => app.open('mobs') },
    { label: 'بایوم‌ها', hint: 'ساختن بایوم با آب‌وهوا، رنگ و اسپاون', icon: 'biome', run: () => app.open('biomes') },
    { label: 'سنگ معدن و درخت', hint: 'فیچر دنیایی با نمودار عمق و تعداد', icon: 'feature', run: () => app.open('features') },
    { label: 'سازه‌ها', hint: 'قالب سازه، جای‌گذاری و صندوق لوت', icon: 'structure', run: () => app.open('structures') },
    { label: 'طلسم‌ها', hint: 'طلسم داده‌محور با هزینه و ناسازگاری', icon: 'enchant', run: () => app.open('enchantments') },
    { label: 'افکت‌ها', hint: 'افکت معجون با ویژگی، آیکون و کار دوره‌ای', icon: 'effect', run: () => app.open('effects') },
    { label: 'ذره‌ها', hint: 'ذره متحرک با فریم، حرکت و اتصال', icon: 'particle', run: () => app.open('particles') },
    { label: 'صداها', hint: 'صدای OGG، برش، دیسک موسیقی و اتصال به بلوک/موجود', icon: 'sound', run: () => app.open('sounds') },
    { label: 'صفحه‌های رابط', hint: 'ساخت GUI با خانه‌ها، پس‌زمینه و قانون شیفت‌کلیک', icon: 'gui', run: () => app.open('guis') },
    { label: 'ماشین‌ها', hint: 'کوره، خردکن، صندوق و مخزن با پردازش و ذخیره‌سازی', icon: 'machine', run: () => app.open('machines') },
    { label: 'قطعه‌های ردستون', hint: 'اهرم، دکمه، چراغ و ناظر با قدرت سیگنال و پیش‌نمایش سیم‌کشی', icon: 'redstone', run: () => app.open('redstone') },
    { label: 'شغل‌ها و معامله‌ها', hint: 'شغل روستایی، ایستگاه کار، جدول معامله و مسافر دوره‌گرد', icon: 'profession', run: () => app.open('professions') },
    { label: 'سازگاری لودرها', hint: 'ماتریس قابلیت Fabric و NeoForge و چیزهایی که هنوز پشتیبانی نمی‌شن', icon: 'target', run: () => app.open('loaders') },
    { label: 'مهاجرت نسخه', hint: 'هدف قدیمی پروژه، گزارش تغییرهای شکسته و پشتیبان قبل از مهاجرت', icon: 'refresh', run: () => app.open('migration') },
    { label: 'انتشار مود', hint: 'payload آزمایشی، چنجلاگ، توکن در کیف کلید و آپلود با تأیید صریح', icon: 'upload', run: () => app.open('publish') },
    { label: 'اشتراک و قالب‌ها', hint: 'بستهٔ zip یا پوشه با پیش‌نمایش فایل‌ها و قالب‌های اصلی بلاکیا', icon: 'share', run: () => app.open('share') },
    { label: 'کارایی و لینت', hint: 'گزارش بودجه‌های ضعیف‌پی‌سی و هشدارهای lint با پیشنهاد رفع', icon: 'speed', run: () => app.open('perf') },
    { label: 'میانبرها', hint: 'پنل میانبرهای صفحه‌کلید و مسیر کامل با کیبورد', icon: 'keyboard', run: () => app.open('shortcuts') },
    { label: 'آموزش گام‌به‌گام', hint: 'از آیتم اول تا jar و تست سرور واقعی', icon: 'sparkle', run: () => app.open('tutorial') },
    { label: 'راهنمای آفلاین', hint: 'همهٔ راهنماها بدون اینترنت', icon: 'info', run: () => app.open('help') },
    { label: 'تست درون‌دنیایی', hint: 'تست‌های GameTest برای بلوک، موجود، ماشین و لوت', icon: 'gametest', run: () => app.open('gametests') },
    { label: 'تحلیل کرش', hint: 'خواندن crash-report و latest.log با توضیح فارسی و گزارش پاک‌شده', icon: 'crash', run: () => app.open('crash') },
    { label: 'تست کلاینت', hint: 'بررسی مدل‌ها و بافت‌های کلاینت توی jar و دنیای تست جدا', icon: 'export', run: () => app.open('playtest') },
    { label: 'گیاه‌ها', hint: 'گیاه با مراحل رشد، کود استخوانی و جایزهٔ هر مرحله', icon: 'crop', run: () => app.open('crops') },
    { label: 'مایع‌ها', hint: 'مایع با بافت متحرک، ویسکوزیته، سطل و بلوک مایع', icon: 'fluid', run: () => app.open('fluids') },
    { label: 'دستورها', hint: 'دستور Brigadier با شاخه، آرگومان و پیش‌نمایش تکمیل', icon: 'command', run: () => app.open('commands') },
    { label: 'دستاوردها', hint: 'دستاورد با شرط، درخت والد، جایزه و باز کردن دستور ساخت', icon: 'advancement', run: () => app.open('advancements') },
    { label: 'بعدها', hint: 'بعد تازه با آسمان، مه، زمان، بلوک پورتال و تولید زمین', icon: 'dimension', run: () => app.open('dimensions') },
    { label: 'ورود آرشیو', hint: 'خواندن jar، دیتاپک یا ریسورس‌پک و نگاشت داده‌ها به پروژه', icon: 'import', run: () => app.open('imports') },
    { label: 'خروجی دیتاپک و ریسورس‌پک تنها', hint: 'بستهٔ داده‌ای بدون مود با هشدارهای صادقانه', icon: 'export', run: () => app.open('standalone') },
    { label: 'خروجی گرفتن', hint: 'ساختن فایل jar', icon: 'export', run: () => app.open('export') },
    { label: 'باز کردن دستیار', hint: 'تغییر زنده با مرور', icon: 'agent', run: () => app.open('agent') },
    { label: 'ذخیرهٔ پروژه', hint: 'Ctrl + S', icon: 'save', run: () => app.save() },
    { label: 'برگرداندن آخرین کار', hint: 'Ctrl + Z', icon: 'undo', run: () => app.undo() },
    { label: 'تنظیمات', hint: 'ظاهر، میانبر و قانون‌ها', icon: 'settings', run: () => app.open('settings') }
  ];

  let paletteFiltered = $derived(
    paletteActions.filter((a) => {
      const q = paletteQuery.trim().toLowerCase();
      if (!q) return true;
      return t(a.label).toLowerCase().includes(q) || a.label.toLowerCase().includes(q) || t(a.hint).toLowerCase().includes(q) || a.hint.toLowerCase().includes(q);
    })
  );
  $effect(() => {
    if (paletteOpen) {
      paletteIndex = 0;
      queueMicrotask(() => paletteInput?.focus());
    }
  });
  $effect(() => {
    void paletteQuery;
    if (paletteIndex >= paletteFiltered.length) paletteIndex = 0;
  });
  function runPaletteAction(action: { run: () => void }) {
    action.run();
    paletteOpen = false;
  }
  function onPaletteInputKeydown(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      if (paletteFiltered.length) paletteIndex = (paletteIndex + 1) % paletteFiltered.length;
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      if (paletteFiltered.length) paletteIndex = (paletteIndex - 1 + paletteFiltered.length) % paletteFiltered.length;
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const action = paletteFiltered[paletteIndex] ?? paletteFiltered[0];
      if (action) runPaletteAction(action);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      paletteOpen = false;
    }
  }

  function textureOfSelected(): TextureNode | null {
    if (!app.snapshot || !app.selectedUuid) return null;
    const node = app.node(app.selectedUuid);
    if (!node) return null;
    if (node.kind === 'texture') return node;
    if ((node.kind === 'item' || node.kind === 'block' || node.kind === 'mob') && node.textureRef) {
      const t = app.snapshot.project.nodes[node.textureRef];
      if (t && t.kind === 'texture') return t;
    }
    return null;
  }

  function nodeId(node: Node): string {
    if (node.kind === 'lang_entry') return node.key;
    if (node.kind === 'food_profile') return node.itemUuid;
    if (node.kind === 'tool_profile') return node.itemUuid;
    if (node.kind === 'config_key') return node.key;
    if (node.kind === 'direct_java') return node.className;
    return node.id;
  }

  function selectedName(node: Node | null): string {
    if (!node) return '';
    if (node.kind === 'item' || node.kind === 'block' || node.kind === 'armor_set' || node.kind === 'model' || node.kind === 'loot_table' || node.kind === 'creative_tab' || node.kind === 'mob' || node.kind === 'biome' || node.kind === 'feature' || node.kind === 'structure' || node.kind === 'enchantment' || node.kind === 'effect' || node.kind === 'particle' || node.kind === 'sound' || node.kind === 'gui_screen' || node.kind === 'machine' || node.kind === 'redstone' || node.kind === 'profession' || node.kind === 'crop' || node.kind === 'fluid' || node.kind === 'command' || node.kind === 'advancement' || node.kind === 'dimension' || node.kind === 'config_key') return node.nameFa || node.nameEn || (node.kind === 'config_key' ? node.key : node.id);
    if (node.kind === 'tag_set') return node.id;
    if (node.kind === 'direct_java') return node.className;
    if (node.kind === 'lang_entry') return node.key;
    if (node.kind === 'food_profile') return 'غذا';
    if (node.kind === 'tool_profile') return 'ابزار';
    return node.id;
  }

  function kindLabel(node: Node): string {
    switch (node.kind) {
      case 'item':
        return 'آیتم';
      case 'block':
        return 'بلوک';
      case 'texture':
        return 'بافت';
      case 'recipe':
        return 'دستور ساخت';
      case 'lang_entry':
        return 'متن زبان';
      case 'food_profile':
        return 'غذا';
      case 'tool_profile':
        return 'ابزار';
      case 'armor_set':
        return 'زره کامل';
      case 'model':
        return 'مدل';
      case 'loot_table':
        return 'جدول لوت';
      case 'tag_set':
        return 'تگ';
      case 'creative_tab':
        return 'تب کریتیو';
      case 'mob':
        return 'موجود';
      case 'biome':
        return 'بایوم';
      case 'feature':
        return 'فیچر دنیا';
      case 'structure':
        return 'سازه';
      case 'enchantment':
        return 'طلسم';
      case 'effect':
        return 'افکت';
      case 'particle':
        return 'ذره';
      case 'sound':
        return 'صدا';
      case 'gui_screen':
        return 'صفحهٔ رابط';
      case 'machine':
        return 'ماشین';
      case 'redstone':
        return 'قطعهٔ ردستون';
      case 'profession':
        return 'شغل و معامله';
      case 'crop':
        return 'گیاه';
      case 'fluid':
        return 'مایع';
      case 'command':
        return 'دستور';
      case 'advancement':
        return 'دستاورد';
      case 'dimension':
        return 'بعد';
      case 'config_key':
        return 'تنظیم';
      case 'direct_java':
        return 'جاوا';
    }
  }

  function faDigits(value: number): string {
    return value.toLocaleString('fa-IR');
  }

  function onKeydown(e: KeyboardEvent) {
    const mod = e.ctrlKey || e.metaKey;
    const target = e.target as HTMLElement | null;
    const typing =
      target &&
      (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);
    if (mod && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      paletteOpen = !paletteOpen;
      paletteQuery = '';
      paletteIndex = 0;
      return;
    }
    if (paletteOpen && e.key === 'Escape') {
      paletteOpen = false;
      return;
    }
    if (typing) return;
    if (mod && e.key.toLowerCase() === 's') {
      e.preventDefault();
      app.save();
    } else if (mod && e.key.toLowerCase() === 'z' && !e.shiftKey) {
      e.preventDefault();
      app.undo();
    } else if ((mod && e.key.toLowerCase() === 'y') || (mod && e.shiftKey && e.key.toLowerCase() === 'z')) {
      e.preventDefault();
      app.redo();
    } else if (mod && e.key.toLowerCase() === 'e') {
      e.preventDefault();
      app.open('export');
    } else if (e.key === 'Escape' && !paletteOpen) {
      if (app.screen !== 'objects') app.open('objects');
    }
  }

  onMount(() => {
    initLocale();
    app.init().finally(() => {
      let onboarded = false;
      try { onboarded = localStorage.getItem('blockia.onboarded') === '1'; } catch {}
      showOnboarding = !onboarded && Boolean(app.snapshot) && Object.keys(app.snapshot?.project.nodes ?? {}).length === 0;
      mountSyncedCursor();
      mounted = true;
      (window as unknown as { __blockiaReady?: boolean }).__blockiaReady = true;
    });
    const onCursor = (ev: Event) => {
      const c = (ev as CustomEvent<AgentCursor | null>).detail;
      agentCursor = c && c.visible ? c : null;
    };
    const mountSyncedCursor = () => {
      const c = app.snapshot?.agent.cursor;
      if (c && c.visible) agentCursor = c;
    };
    window.addEventListener('blockia:cursor', onCursor);
    window.addEventListener('keydown', onKeydown);
    const w = window as unknown as { __blockiaApp?: unknown };
    w.__blockiaApp = {
      openScreen: (s: ScreenName) => app.open(s),
      selectByUuid: (uuid: string) => app.select(uuid),
      selectByRegistryId: (id: string) => {
        const node = app.sortedNodes().find((n) => registryId(n) === id);
        if (node) app.select(node.uuid);
        return node?.uuid ?? null;
      },
      getSnapshot: () => app.snapshot,
      run: (command: unknown) => app.runCommand(command as never),
      openPalette: () => (paletteOpen = true),
      setLocale: (l: 'fa' | 'en') => { if (l === 'en' || l === 'fa') toggleLocale(); }
    };
    return () => {
      window.removeEventListener('keydown', onKeydown);
      window.removeEventListener('blockia:cursor', onCursor);
    };
  });

  const selected = $derived(app.selectedNode());
  const selectedTex = $derived(textureOfSelected());
  const selectedFood = $derived.by(() => {
    if (!app.snapshot || !selected || selected.kind !== 'item') return null;
    const found = Object.values(app.snapshot.project.nodes).find(
      (n) => n.kind === 'food_profile' && n.itemUuid === selected.uuid
    );
    return found && found.kind === 'food_profile' ? found : null;
  });
  const errCount = $derived(app.snapshot?.validation.errors.length ?? 0);
  const warnCount = $derived(app.snapshot?.validation.warnings.length ?? 0);
  const projectEmpty = $derived((app.snapshot && Object.keys(app.snapshot.project.nodes).length === 0) ?? true);
</script>

<div class="shell" dir={i18n.locale === 'fa' ? 'rtl' : 'ltr'}>
  <a class="skip-link" href="#main-panel">{t('رفتن به پنل اصلی')}</a>
  <header class="topbar">
    <div class="cluster brand-cluster">
      <div class="brand" title={t('بلاکیا')}>
        <img src={logoUrl} alt="" width="21" height="21" />
        <span>{t('بلاکیا')}</span>
      </div>
      {#if app.snapshot}
        <div class="project-chip" title={app.snapshot.project.meta.nameEn}>
          <span class="pname ellipsis">{app.snapshot.project.meta.nameFa}</span>
          <span class="ltr mono pid">v{app.snapshot.project.meta.version}</span>
        </div>
        <span class="pill ok save-pill" title="Ctrl + S">
          <span class="dot"></span>
          {app.saving ? t('داره ذخیره می‌شه…') : t('ذخیره شده')}
        </span>
      {/if}
    </div>

    <div class="cluster actions">
      <button
        class="icon-btn"
        disabled={!app.snapshot?.canUndo || app.busy}
        onclick={() => app.undo()}
        aria-label={t('برگرداندن آخرین کار')}
        title={t('برگرد (Ctrl+Z)')}
        data-testid="undo"
      >
        <Icon name="undo" size={16} />
      </button>
      <button
        class="icon-btn"
        disabled={!app.snapshot?.canRedo || app.busy}
        onclick={() => app.redo()}
        aria-label={t('انجام دوباره')}
        title={t('دوباره (Ctrl+Y)')}
        data-testid="redo"
      >
        <Icon name="redo" size={16} />
      </button>
      <button
        class="icon-btn"
        onclick={() => app.save()}
        aria-label={t('ذخیره (Ctrl+S)')}
        title={t('ذخیره (Ctrl+S)')}
        data-testid="save"
      >
        <Icon name="save" size={16} />
      </button>
      <span class="sep"></span>
      <span class="pill target-pill ltr mono" title="نسخهٔ هدف خروجی">
        Fabric {app.snapshot?.project.meta.target.minecraft ?? '26.4.1'}
      </span>
      <button
        class="btn ghost top-btn"
        class:active={app.screen === 'agent'}
        onclick={() => app.open('agent')}
        data-testid="open-agent"
      >
        <Icon name="agent" size={15} />
        {t('دستیار')}
      </button>
      <button
        class="btn ghost top-btn"
        onclick={() => app.open('help')}
        aria-label={t('راهنمای آفلاین')}
        title={t('راهنمای آفلاین')}
        data-testid="open-help"
      >
        <Icon name="info" size={14} />
      </button>
      <button
        class="btn ghost top-btn"
        onclick={toggleLocale}
        aria-label={i18n.locale === 'fa' ? 'Switch UI to English' : 'تغییر زبان به فارسی'}
        title={i18n.locale === 'fa' ? 'English UI' : 'رابط فارسی'}
        data-testid="locale-toggle"
      >
        <span class="ltr mono">{i18n.locale === 'fa' ? 'EN' : 'فا'}</span>
      </button>
      <button class="btn primary top-btn" onclick={() => app.open('export')} data-testid="open-export">
        <Icon name="export" size={14} />
        {t('خروجی مود')}
      </button>
    </div>
  </header>

  <nav class="rail" aria-label={t('ردیف ابزار')}>
    {#each rail as item (item.id)}
      <button
        class="rail-btn"
        class:active={app.screen === item.id || (item.id === 'objects' && (app.screen === 'item' || app.screen === 'armor' || app.screen === 'model' || app.screen === 'loot' || app.screen === 'tags' || app.screen === 'language' || app.screen === 'tabs' || app.screen === 'mobs' || app.screen === 'biomes' || app.screen === 'features' || app.screen === 'structures' || app.screen === 'enchantments' || app.screen === 'effects' || app.screen === 'particles' || app.screen === 'sounds' || app.screen === 'guis' || app.screen === 'machines' || app.screen === 'loaders' || app.screen === 'migration' || app.screen === 'publish' || app.screen === 'share' || app.screen === 'perf' || app.screen === 'shortcuts' || app.screen === 'tutorial' || app.screen === 'help' || app.screen === 'gametests' || app.screen === 'crash' || app.screen === 'playtest' || app.screen === 'crops' || app.screen === 'fluids' || app.screen === 'commands' || app.screen === 'block'))}
        onclick={() => app.open(item.id)}
        aria-label={t(item.label)}
        aria-current={app.screen === item.id ? 'page' : undefined}
        title={t(item.label)}
        data-screen={item.id}
        data-testid={`rail-${item.id}`}
      >
        <Icon name={item.icon} size={18} />
        <span class="tip">{t(item.label)}</span>
      </button>
    {/each}
    <span class="rail-spacer"></span>
    <button
      class="rail-status"
      title={`${faDigits(errCount)} ایراد و ${faDigits(warnCount)} هشدار — بررسی پروژه`}
      aria-label="بررسی پروژه"
      onclick={() => app.open('validation')}
      data-testid="rail-validation-status"
    >
      {#if errCount > 0}
        <span class="status-dot warn"></span>
        <span class="status-num">{faDigits(errCount)}</span>
      {:else if warnCount > 0}
        <span class="status-dot soft"></span>
        <span class="status-num">{faDigits(warnCount)}</span>
      {:else}
        <span class="status-dot ok"></span>
      {/if}
    </button>
  </nav>

  <main class="stage-wrap">
    <section class="preview-stage" aria-label="بوم پیش‌نمایش">
      <div class="ambient a1"></div>
      <div class="ambient a2"></div>
      <div class="grid-floor"></div>
      {#if projectEmpty}
        <div class="hero">
          <div class="hero-mark">
            <img src={logoUrl} alt="بلاکیا" width="72" height="72" />
          </div>
          <h1>یه مود بساز، بی‌اینکه کد بنویسی.</h1>
          <p>
            آیتم، بلوک، بافت و دستور ساخت رو با هم می‌سازیم؛ آخرش یه فایل jar واقعی برای ماینکرفت ۲۶.۴.۱ می‌گیری.
          </p>
          <div class="hero-actions">
            <button class="btn primary big" data-testid="demo-load" onclick={() => app.loadDemo()}>
              <Icon name="sparkle" size={16} />
              یه پروژهٔ نمونه باز کن
            </button>
            <button class="btn big" onclick={() => app.open('shortcuts')} data-testid="open-shortcuts">
              <Icon name="keyboard" size={16} />
              {t('میانبرها')}
            </button>
          </div>
        </div>
      {:else if selected}
        <Preview3D panelOpen={!app.panelCollapsed} />
        <div class="stage-chip">
          <span class="pill accent">{kindLabel(selected)}</span>
          <div class="stage-chip-meta">
            <div class="stage-name ellipsis">{selectedName(selected)}</div>
            <div class="ltr mono stage-id ellipsis">{nodeId(selected)}</div>
          </div>
          {#if selectedTex}
            <PixelSwatch pixels={selectedTex.pixels} size={selectedTex.size} display={34} radius={6} label="بافت" />
          {/if}
          {#if selected.kind === 'block'}
            <span class="pill" title="نور بلوک">نور {faDigits(selected.light)}</span>
            <span class="pill" title="سختی بلوک">سختی {faDigits(selected.hardness)}</span>
          {/if}
        </div>
        {#if selected.kind === 'item'}
          <div class="view-toggle" role="group" aria-label="حالت نمایش آیتم">
            <button
              class="vt-btn"
              class:active={app.itemViewMode === 'inventory'}
              onclick={() => (app.itemViewMode = 'inventory')}
              aria-pressed={app.itemViewMode === 'inventory'}
              data-testid="view-inventory"
            >
              <Icon name="cube" size={12} />
              توی کیف
            </button>
            <button
              class="vt-btn"
              class:active={app.itemViewMode === 'handheld'}
              onclick={() => (app.itemViewMode = 'handheld')}
              aria-pressed={app.itemViewMode === 'handheld'}
              data-testid="view-handheld"
            >
              <Icon name="item" size={12} />
              توی دست
            </button>
          </div>
        {/if}
        {#if selectedFood}
          <div class="food-hud" data-testid="food-hud">
            <HungerBar hunger={selectedFood.hunger} saturation={selectedFood.saturation} compact />
          </div>
        {/if}
        {#if app.snapshot}
          <div class="stage-stats">
            <span class="pill">{faDigits(app.snapshot.validation.errors.length)} ایراد</span>
            <span class="pill">{faDigits(app.snapshot.validation.warnings.length)} هشدار</span>
            <span class="pill">{faDigits(Object.keys(app.snapshot.project.nodes).length)} شیء</span>
          </div>
        {/if}
      {:else}
        <div class="hero">
          <div class="hero-mark"><img src={logoUrl} alt="" width="64" height="64" /></div>
          <p>از لیست سمت راست یه شیء رو انتخاب کن.</p>
        </div>
      {/if}
      {#if agentCursor}
        <div
          class="agent-cursor"
          style:left={`${agentCursor.x * 100}%`}
          style:top={`${agentCursor.y * 100}%`}
          data-testid="agent-cursor"
          aria-hidden="true"
        >
          <span class="cursor-ring"></span>
          <span class="cursor-dot"></span>
          <span class="cursor-tag"><Icon name="agent" size={11} /> {agentCursor.labelFa}</span>
        </div>
      {/if}
      <div class="creator" aria-label="سازنده">
        <img src={logoUrl} alt="" width="12" height="12" />
        <span>{t('ساختهٔ امین')}</span>
      </div>
    </section>

    {#if app.snapshot}
      <section class="panel" id="main-panel" tabindex="-1" class:collapsed={app.panelCollapsed} aria-label={t(titles[app.screen].title)}>
        <header class="panel-head">
          <div class="panel-title">
            <span class="picon"><Icon name={titles[app.screen].icon} size={15} /></span>
            <span>{t(titles[app.screen].title)}</span>
          </div>
          <div class="row">
            {#if app.screen !== 'objects'}
              <button class="icon-btn" onclick={() => app.open('objects')} aria-label="برگشت به شیءها" title="شیءها">
                <Icon name="cube" size={15} />
              </button>
            {/if}
            <button
              class="icon-btn"
              onclick={() => (app.panelCollapsed = !app.panelCollapsed)}
              aria-label={app.panelCollapsed ? 'باز کردن پنل' : 'بستن پنل'}
              title={app.panelCollapsed ? 'باز کن' : 'ببند'}
            >
              <Icon name="close" size={15} />
            </button>
          </div>
        </header>
        <div class="panel-content">
          {#if app.screen === 'objects'}
            <ObjectsPanel />
          {:else if app.screen === 'history'}
            <HistoryPanel />
          {:else if app.screen === 'settings'}
            <SettingsPanel />
          {:else if app.screen === 'item'}
            <ItemPanel />
          {:else if app.screen === 'armor'}
            <ArmorPanel />
          {:else if app.screen === 'model'}
            <ModelPanel />
          {:else if app.screen === 'loot'}
            <LootPanel />
          {:else if app.screen === 'tags'}
            <TagPanel />
          {:else if app.screen === 'language'}
            <LanguagePanel />
          {:else if app.screen === 'tabs'}
            <CreativeTabsPanel />
          {:else if app.screen === 'mobs'}
            <MobPanel />
          {:else if app.screen === 'biomes'}
            <BiomePanel />
          {:else if app.screen === 'features'}
            <FeaturePanel />
          {:else if app.screen === 'structures'}
            <StructurePanel />
          {:else if app.screen === 'enchantments'}
            <EnchantPanel />
          {:else if app.screen === 'effects'}
            <EffectPanel />
          {:else if app.screen === 'particles'}
            <ParticlePanel />
          {:else if app.screen === 'sounds'}
            <SoundPanel />
          {:else if app.screen === 'guis'}
            <GuiPanel />
          {:else if app.screen === 'machines'}
            <MachinePanel />
          {:else if app.screen === 'redstone'}
            <RedstonePanel />
          {:else if app.screen === 'professions'}
            <ProfessionPanel />
          {:else if app.screen === 'loaders'}
            <TargetPanel />
          {:else if app.screen === 'migration'}
            <MigrationPanel />
          {:else if app.screen === 'publish'}
            <PublishPanel />
          {:else if app.screen === 'share'}
            <SharePanel />
          {:else if app.screen === 'perf'}
            <PerfPanel />
          {:else if app.screen === 'shortcuts'}
            <ShortcutsPanel />
          {:else if app.screen === 'tutorial'}
            <TutorialPanel />
          {:else if app.screen === 'help'}
            <HelpPanel />
          {:else if app.screen === 'gametests'}
            <GametestPanel />
          {:else if app.screen === 'crash'}
            <CrashPanel />
          {:else if app.screen === 'playtest'}
            <PlaytestPanel />
          {:else if app.screen === 'crops'}
            <CropPanel />
          {:else if app.screen === 'fluids'}
            <FluidPanel />
          {:else if app.screen === 'commands'}
            <CommandPanel />
          {:else if app.screen === 'advancements'}
            <AdvancementPanel />
          {:else if app.screen === 'dimensions'}
            <DimensionPanel />
          {:else if app.screen === 'imports'}
            <ImportPanel />
          {:else if app.screen === 'standalone'}
            <StandalonePanel />
          {:else if app.screen === 'config'}
            <ConfigPanel />
          {:else if app.screen === 'java'}
            <DirectJavaPanel />
          {:else if app.screen === 'block'}
            <BlockPanel />
          {:else if app.screen === 'painter'}
            <PainterPanel />
          {:else if app.screen === 'recipe'}
            <RecipePanel />
          {:else if app.screen === 'export'}
            <ExportPanel />
          {:else if app.screen === 'agent'}
            <AgentPanel />
          {:else if app.screen === 'validation'}
            <ValidationPanel />
          {/if}
        </div>
      </section>
    {/if}
  </main>

  {#if app.toast}
    <div class="toast" class:ok={app.toast.kind === 'ok'} class:error={app.toast.kind === 'error'} role="status">
      <Icon
        name={app.toast.kind === 'error' ? 'warning' : app.toast.kind === 'ok' ? 'check' : 'info'}
        size={15}
      />
      <div class="grow">
        <div class="toast-text">{app.toast.text}</div>
        {#if app.toast.detail}
          <div class="toast-detail ltr mono ellipsis">{app.toast.detail}</div>
        {/if}
      </div>
      <button class="icon-btn" onclick={() => (app.toast = null)} aria-label="بستن پیام">
        <Icon name="close" size={13} />
      </button>
    </div>
  {/if}

  {#if paletteOpen}
    <div class="overlay" onclick={() => (paletteOpen = false)} role="presentation">
      <div class="palette" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" aria-label={t('جست‌وجوی دستورها')}>
        <div class="palette-search">
          <Icon name="search" size={16} />
          <input
            class="input"
            placeholder={t('چی کار کنم؟')}
            bind:this={paletteInput}
            bind:value={paletteQuery}
            onkeydown={onPaletteInputKeydown}
            role="combobox"
            aria-expanded="true"
            aria-controls="palette-list"
            aria-autocomplete="list"
            aria-activedescendant={paletteFiltered[paletteIndex] ? `palette-opt-${paletteIndex}` : undefined}
            aria-label={t('جست‌وجوی دستور')}
            data-testid="palette-input"
          />
          <kbd class="ltr mono">Esc</kbd>
        </div>
        <div class="palette-list" id="palette-list" role="listbox">
          {#each paletteFiltered as action, i (action.label)}
            <button
              id={`palette-opt-${i}`}
              class="palette-item"
              class:active={i === paletteIndex}
              role="option"
              aria-selected={i === paletteIndex}
              onmouseenter={() => (paletteIndex = i)}
              onclick={() => runPaletteAction(action)}
              data-testid={`palette-option-${i}`}
            >
              <Icon name={action.icon} size={16} />
              <span class="grow">
                <span class="p-label">{t(action.label)}</span>
                <span class="p-hint">{t(action.hint)}</span>
              </span>
            </button>
          {/each}
          {#if paletteFiltered.length === 0}
            <p class="no-palette">{t('چیزی پیدا نشد.')}</p>
          {/if}
        </div>
      </div>
    </div>
  {/if}

  {#if showOnboarding}
    <OnboardingWizard onDone={() => (showOnboarding = false)} />
  {/if}
  {#if !mounted}
    <div class="boot">{t('بلاکیا داره آماده می‌شه…')}</div>
  {/if}
</div>

<style>
  .shell {
    position: relative;
    width: 100%;
    height: 100%;
    display: grid;
    grid-template-columns: var(--rail-w) minmax(0, 1fr);
    grid-template-rows: var(--topbar-h) minmax(0, 1fr);
    background: var(--bg-0);
  }

  .topbar {
    grid-column: 1 / 3;
    grid-row: 1;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 0 8px;
    background: linear-gradient(180deg, rgba(20, 28, 40, 0.98), rgba(12, 18, 27, 0.98));
    border-bottom: 1px solid var(--border);
    z-index: 40;
    min-width: 0;
  }
  .cluster {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 6px;
    font-weight: 800;
    font-size: 14px;
    letter-spacing: 0.01em;
    color: var(--text);
    padding-inline-end: 6px;
    white-space: nowrap;
  }
  .project-chip {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 9px;
    border-radius: 99px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.035);
    max-width: 170px;
    min-width: 0;
  }
  .pname {
    font-size: 11.5px;
    color: var(--text-soft);
  }
  .pid {
    font-size: 9.5px;
    color: var(--faint);
  }
  .save-pill .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--ok);
    box-shadow: 0 0 8px rgba(102, 224, 176, 0.6);
  }
  .actions {
    gap: 4px;
  }
  .sep {
    width: 1px;
    height: 18px;
    background: var(--border);
    margin: 0 3px;
  }
  .target-pill {
    font-size: 10px;
    padding: 2px 7px;
    color: var(--text-soft);
    border-color: var(--border);
  }
  .top-btn {
    min-height: 26px;
    padding: 2px 9px;
    font-size: 11.5px;
  }
  .top-btn.active {
    border-color: rgba(255, 180, 84, 0.4);
    color: var(--accent);
    background: var(--accent-soft);
  }

  .rail {
    grid-column: 1;
    grid-row: 2;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 6px 0;
    background: linear-gradient(180deg, #111925, #0c121b);
    border-left: 1px solid var(--border);
    z-index: 35;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .rail::-webkit-scrollbar {
    display: none;
  }
  @media (max-height: 700px) {
    .rail {
      gap: 2px;
      padding: 3px 0;
    }
    .rail-btn {
      width: 27px;
      height: 27px;
    }
  }
  .rail-btn {
    position: relative;
    width: 29px;
    height: 29px;
    display: grid;
    place-items: center;
    border-radius: 9px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--muted);
    transition: color var(--t-fast) var(--ease), background var(--t-fast) var(--ease),
      transform var(--t-fast) var(--ease);
  }
  .rail-btn:hover {
    color: var(--text);
    background: var(--surface-hover);
  }
  .rail-btn:active {
    transform: scale(0.93);
  }
  .rail-btn.active {
    color: var(--accent);
    background: var(--accent-soft);
    border-color: rgba(255, 180, 84, 0.32);
  }
  .rail-btn.active::after {
    content: '';
    position: absolute;
    right: -4px;
    top: 7px;
    bottom: 7px;
    width: 2.5px;
    border-radius: 99px;
    background: var(--accent);
    box-shadow: 0 0 10px var(--accent-glow);
  }
  .rail-btn .tip {
    position: absolute;
    right: calc(100% + 9px);
    top: 50%;
    transform: translateY(-50%) translateX(4px);
    padding: 3px 8px;
    border-radius: 7px;
    background: #0a1018;
    border: 1px solid var(--border-strong);
    color: var(--text);
    font-size: 11px;
    white-space: nowrap;
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--t-fast) var(--ease), transform var(--t-fast) var(--ease);
    box-shadow: var(--shadow-pop);
    z-index: 80;
  }
  .rail-btn:hover .tip {
    opacity: 1;
    transform: translateY(-50%) translateX(0);
  }
  .rail-spacer {
    flex: 1 1 auto;
  }
  .rail-status {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 4px 2px;
    font-size: 9px;
    color: var(--muted);
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    transition: background var(--t-fast) var(--ease), border-color var(--t-fast) var(--ease);
  }
  .rail-status:hover {
    background: var(--surface-hover);
    border-color: var(--border);
  }
  .status-dot.soft {
    background: var(--warn);
    box-shadow: 0 0 8px rgba(255, 209, 102, 0.45);
  }
  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .status-dot.ok {
    background: var(--ok);
    box-shadow: 0 0 8px rgba(102, 224, 176, 0.5);
  }
  .status-dot.warn {
    background: var(--warn);
    box-shadow: 0 0 8px rgba(255, 209, 102, 0.5);
  }

  .stage-wrap {
    grid-column: 2;
    grid-row: 2;
    position: relative;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .preview-stage {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: radial-gradient(120% 95% at 50% 38%, #1a2435 0%, #101722 46%, #080c12 100%);
  }
  .ambient {
    position: absolute;
    border-radius: 50%;
    filter: blur(70px);
    opacity: 0.5;
    pointer-events: none;
    animation: drift 14s ease-in-out infinite alternate;
  }
  .a1 {
    width: 420px;
    height: 420px;
    right: 8%;
    top: 4%;
    background: radial-gradient(circle, rgba(255, 180, 84, 0.28), transparent 68%);
  }
  .a2 {
    width: 380px;
    height: 380px;
    left: 10%;
    bottom: -4%;
    background: radial-gradient(circle, rgba(94, 170, 255, 0.2), transparent 68%);
    animation-delay: -6s;
  }
  .grid-floor {
    position: absolute;
    left: 50%;
    bottom: 8%;
    width: 120%;
    height: 46%;
    transform: translateX(-50%) perspective(500px) rotateX(64deg);
    background-image: linear-gradient(rgba(150, 180, 220, 0.1) 1px, transparent 1px),
      linear-gradient(90deg, rgba(150, 180, 220, 0.1) 1px, transparent 1px);
    background-size: 44px 44px;
    mask-image: radial-gradient(ellipse at 50% 40%, black 0%, transparent 72%);
    pointer-events: none;
  }
  .hero {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 11px;
    padding: 30px 360px 30px 30px;
    text-align: center;
  }
  .hero.mark-only {
    padding-right: 30px;
    gap: 6px;
  }
  .hero-mark {
    width: 108px;
    height: 108px;
    display: grid;
    place-items: center;
    border-radius: 30px;
    background: radial-gradient(circle at 35% 28%, #2a3649, #111925);
    border: 1px solid var(--border-strong);
    box-shadow: 0 24px 55px rgba(0, 0, 0, 0.55), 0 0 45px rgba(255, 180, 84, 0.14);
    animation: floaty 5.5s ease-in-out infinite alternate;
  }
  .hero-mark.big-mark {
    width: 128px;
    height: 128px;
    border-radius: 34px;
    opacity: 0.92;
  }
  .hero h1 {
    margin: 6px 0 0;
    font-size: clamp(20px, 2.4vw, 30px);
    font-weight: 800;
    letter-spacing: -0.01em;
    color: var(--text);
    text-shadow: 0 2px 24px rgba(0, 0, 0, 0.5);
  }
  .hero p {
    margin: 0;
    max-width: 520px;
    color: var(--text-soft);
    font-size: 13px;
    line-height: 1.9;
  }
  .stage-note {
    color: var(--muted) !important;
    font-size: 12px !important;
  }
  .hero-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    justify-content: center;
    margin-top: 8px;
  }
  .btn.big {
    min-height: 36px;
    padding: 6px 16px;
    font-size: 13px;
  }
  .stage-chip {
    position: absolute;
    top: 46px;
    left: 12px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 9px;
    border-radius: 12px;
    background: var(--panel);
    border: 1px solid var(--border);
    backdrop-filter: blur(12px);
    box-shadow: var(--shadow-pop);
    max-width: 320px;
    z-index: 5;
  }
  .stage-chip-meta {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0;
  }
  .stage-name {
    font-size: 12px;
    font-weight: 600;
    max-width: 160px;
  }
  .stage-id {
    font-size: 9.5px;
    color: var(--faint);
    max-width: 160px;
  }
  .view-toggle {
    position: absolute;
    top: 46px;
    left: 12px;
    margin-left: 270px;
    display: inline-flex;
    gap: 2px;
    padding: 2px;
    border-radius: 9px;
    background: rgba(11, 17, 26, 0.78);
    border: 1px solid var(--border);
    backdrop-filter: blur(10px);
    z-index: 6;
  }
  .vt-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 8px;
    border-radius: 7px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--muted);
    font-size: 10.5px;
    white-space: nowrap;
  }
  .vt-btn:hover {
    color: var(--text);
  }
  .vt-btn.active {
    color: var(--accent);
    background: var(--accent-soft);
    border-color: rgba(255, 180, 84, 0.36);
  }
  .food-hud {
    position: absolute;
    bottom: 42px;
    left: 12px;
    min-width: 150px;
    padding: 6px 8px;
    border-radius: 10px;
    background: rgba(10, 15, 23, 0.72);
    border: 1px solid rgba(232, 132, 60, 0.3);
    backdrop-filter: blur(10px);
    box-shadow: var(--shadow-pop);
    z-index: 5;
  }
  .stage-stats {
    position: absolute;
    bottom: 10px;
    left: 128px;
    display: flex;
    gap: 6px;
    z-index: 5;
  }

  .panel {
    position: absolute;
    top: 12px;
    right: 12px;
    bottom: 12px;
    width: var(--panel-w);
    max-width: calc(100% - 24px);
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-lg);
    background: var(--panel);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-panel);
    backdrop-filter: blur(18px) saturate(1.1);
    z-index: 20;
    overflow: hidden;
    transition: transform var(--t-med) var(--ease), opacity var(--t-med) var(--ease);
    animation: panel-in var(--t-med) var(--ease);
  }
  .panel.collapsed {
    transform: translateX(calc(100% + 18px));
    opacity: 0;
    pointer-events: none;
  }
  .panel-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 9px 11px;
    border-bottom: 1px solid var(--border);
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.035), transparent);
    flex: 0 0 auto;
  }
  .panel-title {
    display: flex;
    align-items: center;
    gap: 8px;
    font-weight: 700;
    font-size: 12.5px;
    color: var(--text);
    min-width: 0;
  }
  .picon {
    width: 25px;
    height: 25px;
    display: grid;
    place-items: center;
    border-radius: 8px;
    background: var(--accent-soft);
    color: var(--accent);
    border: 1px solid rgba(255, 180, 84, 0.24);
  }
  .panel-content {
    flex: 1 1 auto;
    min-height: 0;
    overflow: hidden;
  }

  .creator {
    position: absolute;
    left: 12px;
    bottom: 10px;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 8px 2px 6px;
    border-radius: 99px;
    color: var(--faint);
    font-size: 10px;
    background: rgba(8, 12, 18, 0.45);
    border: 1px solid rgba(160, 185, 214, 0.1);
    z-index: 4;
    pointer-events: none;
  }

  .toast {
    position: fixed;
    top: 44px;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    align-items: flex-start;
    gap: 8px;
    min-width: 260px;
    max-width: min(520px, calc(100vw - 80px));
    padding: 9px 11px;
    border-radius: 12px;
    background: #111a27;
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow-panel);
    z-index: 100;
    color: var(--text-soft);
    animation: toast-in var(--t-med) var(--ease);
  }
  .toast.ok {
    border-color: rgba(102, 224, 176, 0.38);
  }
  .toast.ok > :global(svg) {
    color: var(--ok);
  }
  .toast.error {
    border-color: rgba(255, 133, 133, 0.42);
  }
  .toast.error > :global(svg) {
    color: var(--danger);
  }
  .toast-text {
    font-size: 12px;
    line-height: 1.6;
    color: var(--text);
  }
  .toast-detail {
    font-size: 10px;
    color: var(--muted);
    margin-top: 1px;
  }

  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(4, 7, 11, 0.55);
    backdrop-filter: blur(4px);
    z-index: 120;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding-top: 92px;
  }
  .palette {
    width: min(480px, calc(100vw - 40px));
    background: #0f1723;
    border: 1px solid var(--border-strong);
    border-radius: 15px;
    box-shadow: 0 28px 70px rgba(0, 0, 0, 0.6);
    overflow: hidden;
    animation: palette-in var(--t-med) var(--ease);
  }
  .palette-search {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border-bottom: 1px solid var(--border);
    color: var(--muted);
  }
  .palette-search .input {
    border: none;
    background: transparent;
    font-size: 13px;
    box-shadow: none;
    padding: 2px;
  }
  .palette-list {
    max-height: 340px;
    overflow-y: auto;
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .palette-item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    text-align: right;
    padding: 8px 9px;
    border-radius: 9px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-soft);
  }
  .palette-item:hover,
  .palette-item.active {
    background: var(--accent-soft);
    border-color: rgba(255, 180, 84, 0.28);
    color: var(--text);
  }
  .p-label {
    display: block;
    font-size: 12px;
  }
  .p-hint {
    display: block;
    font-size: 10.5px;
    color: var(--faint);
  }
  .no-palette {
    margin: 0;
    text-align: center;
    color: var(--muted);
    padding: 16px;
    font-size: 12px;
  }
  .boot {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    background: var(--bg-0);
    color: var(--muted);
    z-index: 200;
  }

  @keyframes panel-in {
    from {
      transform: translateX(-14px);
      opacity: 0;
    }
    to {
      transform: translateX(0);
      opacity: 1;
    }
  }
  @keyframes toast-in {
    from {
      transform: translateX(-50%) translateY(-8px);
      opacity: 0;
    }
    to {
      transform: translateX(-50%) translateY(0);
      opacity: 1;
    }
  }
  @keyframes palette-in {
    from {
      transform: translateY(-8px) scale(0.985);
      opacity: 0;
    }
    to {
      transform: translateY(0) scale(1);
      opacity: 1;
    }
  }
  @keyframes floaty {
    from {
      transform: translateY(-5px);
    }
    to {
      transform: translateY(6px);
    }
  }
  @keyframes drift {
    from {
      transform: translate3d(0, 0, 0) scale(1);
    }
    to {
      transform: translate3d(-26px, 18px, 0) scale(1.07);
    }
  }

  @media (max-width: 1100px) {
    :root {
      --panel-w: 298px;
    }
    .hero {
      padding-right: 330px;
    }
    .target-pill {
      display: none;
    }
  }
  @media (max-width: 900px) {
    .hero {
      padding-right: 24px;
    }
    .panel {
      width: min(310px, calc(100% - 24px));
    }
  }

  .agent-cursor {
    position: absolute;
    width: 2px;
    height: 2px;
    z-index: 28;
    pointer-events: none;
    transition: left 0.75s cubic-bezier(0.22, 1, 0.36, 1), top 0.75s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .cursor-ring {
    position: absolute;
    left: -17px;
    top: -17px;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    border: 2px solid var(--accent);
    box-shadow: 0 0 18px var(--accent-glow);
    animation: cursor-pulse 1.6s ease-out infinite;
  }
  .cursor-dot {
    position: absolute;
    left: -5px;
    top: -5px;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 10px var(--accent);
  }
  .cursor-tag {
    position: absolute;
    right: 12px;
    top: 12px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 8px;
    border-radius: 99px;
    background: rgba(18, 13, 8, 0.92);
    border: 1px solid rgba(255, 180, 84, 0.55);
    color: var(--accent);
    font-size: 10.5px;
    font-weight: 700;
    white-space: nowrap;
    box-shadow: 0 8px 22px rgba(0, 0, 0, 0.45);
  }
  @keyframes cursor-pulse {
    0% {
      transform: scale(0.65);
      opacity: 0.95;
    }
    100% {
      transform: scale(1.35);
      opacity: 0;
    }
  }
</style>
