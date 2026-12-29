<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { t } from '../lib/i18n.svelte';
  import Icon from './Icon.svelte';

  const topics = [
    {
      id: 'start',
      title: 'شروع سریع',
      body: 'از ویزارد اولیه اسم مود و اولین آیتم رو بساز. بعد توی صفحهٔ آموزش، بافت و بلوک و دستور ساخت رو یکی‌یکی اضافه کن و در آخر jar واقعی بگیر. همهٔ این راهنماها داخل خود برنامه‌ست و اینترنت نمی‌خواد.'
    },
    {
      id: 'objects',
      title: 'آیتم‌ها، بلوک‌ها و بافت‌ها',
      body: 'توی صفحهٔ «شیءها» همهٔ محتوای مودت رو می‌بینی. با Ctrl+F جست‌وجو کن یا از دکمه‌های بالا آیتم، بلوک، موجود، زره و مدل بساز. بافت‌ها با قلم‌مو یا تولید خودکار ساخته می‌شن و هیچ فایل مال ماینکرفت توی برنامه نیست.'
    },
    {
      id: 'recipe',
      title: 'دستور ساخت و جدول لوت',
      body: 'دستور ساخت سه در سه‌ست؛ آیتم‌ها رو از خانه‌ها انتخاب کن و نتیجه رو از آیتم یا بلوک موجود بذار. جدول لوت هم برای بلوک، موجود، صندوق و ماهی‌گیری وزن و تعداد هر جایزه رو نگه می‌داره.'
    },
    {
      id: 'export',
      title: 'خروجی مود و تست سرور',
      body: 'صفحهٔ «خروجی مود» اول خلاصهٔ تغییرات رو نشون می‌ده، بعد سورس‌ها رو می‌نویسه و با Gradle فایل jar می‌سازه. دکمهٔ «تست سرور واقعی» jar رو روی یه سرور Fabric بدون صفحه بالا می‌آره تا مطمئن بشی شناسه‌ها و دستور ساخت لود می‌شن.'
    },
    {
      id: 'bus',
      title: 'تاریخچه، Undo و دستیار',
      body: 'هر تغییر از یه مسیر فرمان تایپ‌دار رد می‌شه و توی «تاریخچه» ثبت می‌شه. Ctrl+Z آخرین تراکنش رو برمی‌گردونه. دستیار هم دقیقاً از همین مسیر کار می‌کنه، برای تغییرهای بزرگ و حذف اول پیش‌نمایش و تأیید می‌گیره، و سقف هزینه و دکمهٔ توقف فوری داره.'
    },
    {
      id: 'publish',
      title: 'انتشار و اشتراک‌گذاری',
      body: 'برای Modrinth و CurseForge اول payload آزمایشی بساز و ببین. توکن‌ها فقط توی کیف کلید سیستم ذخیره می‌شن و آپلود بدون تیک تأیید صریح انجام نمی‌شه. برای فرستادن پروژه به دوستت هم می‌تونی zip یا پوشهٔ اشتراک بسازی؛ پیش‌نمایش دقیقاً همهٔ فایل‌ها رو نشون می‌ده.'
    },
    {
      id: 'migrate',
      title: 'مهاجرت پروژه‌های قدیمی',
      body: 'اگه پروژه‌ت با نسخهٔ قدیمی‌تر ماینکرفت یا ابزار ساخته شده، صفحهٔ «مهاجرت نسخه» تغییرهای شکسته رو به فارسی لیست می‌کنه، اول پشتیبان می‌گیره و بعد هدف رو عوض می‌کنه. نسخهٔ پشتیبان با یه کلیک برمی‌گرده.'
    },
    {
      id: 'offline',
      title: 'کار آفلاین و سیستم ضعیف',
      body: 'همهٔ پنل‌ها، راهنما و پیش‌نمایش سه‌بعدی آفلاین کار می‌کنن. حالت سبک توی تنظیمات انیمیشن‌ها و سایه‌ها رو کم می‌کنه و گزارش «کارایی و لینت» می‌گه کدوم بودجه‌ها از حد رد شدن و چطور درستشون کنی.'
    }
  ];
  let query = $state('');
  let open = $state<string>('start');
  const filtered = $derived(
    topics.filter((topic) => {
      const q = query.trim().toLowerCase();
      if (!q) return true;
      return topic.title.toLowerCase().includes(q) || topic.body.toLowerCase().includes(q) || topic.id.includes(q);
    })
  );
</script>

<div class="panel-body" data-testid="help-section">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="info" size={18} /></span>
      <div class="grow">
        <h3>{t('راهنمای داخل برنامه (آفلاین)')}</h3>
        <p class="hint">
          این راهنما کامل داخل خود برنامه ذخیره شده و بدون اینترنت کار می‌کنه. دنبال چه کاری می‌گردی؟ بنویس تا موضوع‌های مرتبط رو ببینی.
        </p>
      </div>
      <button class="btn small" onclick={() => app.open('shortcuts')} data-testid="help-shortcuts">
        <Icon name="keyboard" size={12} /> میانبرها
      </button>
    </div>
    <div class="search-row">
      <Icon name="search" size={14} />
      <input
        class="input"
        type="search"
        placeholder="جست‌وجو در راهنما…"
        bind:value={query}
        aria-label="جست‌وجو در راهنما"
        data-testid="help-search"
      />
    </div>
    <div class="topic-list">
      {#each filtered as topic (topic.id)}
        <div class="topic" class:open={open === topic.id} data-testid={`help-topic-${topic.id}`}>
          <button class="topic-head" onclick={() => (open = open === topic.id ? '' : topic.id)} aria-expanded={open === topic.id}>
            <Icon name="chevron" size={12} />
            <span>{topic.title}</span>
          </button>
          {#if open === topic.id || query.trim()}
            <p>{topic.body}</p>
          {/if}
        </div>
      {/each}
      {#if filtered.length === 0}
        <p class="hint" data-testid="help-empty">برای این عبارت موضوعی پیدا نشد؛ یه کلمهٔ ساده‌تر مثل «خروجی» یا «بافت» بنویس.</p>
      {/if}
    </div>
    <div class="offline-note" data-testid="help-offline-note">
      <Icon name="shield" size={12} /> راهنمای آفلاین — بدون هیچ درخواست اینترنتی
    </div>
  </section>
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 9px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: start; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(140,200,255,0.14); color: #a9d1ff; flex: 0 0 auto; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 10.8px; line-height: 1.75; color: var(--muted); }
  .search-row { display: flex; align-items: center; gap: 6px; padding: 0 8px; border-radius: 9px; border: 1px solid var(--border); background: rgba(0,0,0,0.22); }
  .search-row input { flex: 1; border: 0; background: transparent; padding: 7px 2px; outline: none; }
  .topic-list { display: flex; flex-direction: column; gap: 5px; }
  .topic { border-radius: 9px; border: 1px solid rgba(255,255,255,0.07); background: rgba(0,0,0,0.14); overflow: hidden; }
  .topic.open { border-color: rgba(160,210,255,0.3); }
  .topic-head { width: 100%; display: flex; align-items: center; gap: 5px; padding: 7px 8px; border: 0; background: transparent; color: var(--text); font-family: inherit; font-size: 11px; font-weight: 600; text-align: start; }
  .topic.open .topic-head svg { transform: rotate(90deg); }
  .topic p { margin: 0; padding: 0 9px 8px 22px; font-size: 10.5px; line-height: 1.8; color: var(--muted); }
  .offline-note { display: flex; align-items: center; gap: 5px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(95,220,140,0.28); background: rgba(95,220,140,0.05); color: #9fe8bd; font-size: 10px; }
  .small { font-size: 10.5px; }
</style>
