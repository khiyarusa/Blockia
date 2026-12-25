<script lang="ts">
  // Stage 00 skeleton shell; stage 03 adds the full RTL design system.
  let status = $state('در حال آماده‌سازی…');
  $effect(() => {
    fetch('/api/health')
      .then((r) => r.json())
      .then((d) => (status = `هسته آماده است — ${d.app}`))
      .catch(() => (status = 'هسته در دسترس نیست'));
  });
</script>

<main class="shell">
  <header class="topbar">
    <span class="brand">بلاکیا</span>
    <span class="status">{status}</span>
  </header>
  <section class="canvas" aria-label="بوم پیش‌نمایش">
    <p>بوم خالی</p>
  </section>
</main>

<style>
  .shell {
    display: grid;
    grid-template-rows: 40px 1fr;
    width: 100%;
    height: 100%;
  }
  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 14px;
    background: #171b21;
    border-bottom: 1px solid #262d36;
  }
  .brand {
    font-weight: 700;
  }
  .status {
    font-size: 12px;
    color: #94a3b3;
  }
  .canvas {
    display: grid;
    place-items: center;
    background: radial-gradient(circle at 50% 40%, #1c2530, #0e1115 70%);
  }
</style>
