<script lang="ts">
  import Icon from './Icon.svelte';
  interface Props {
    icon: string;
    title: string;
    text: string;
  }
  let { icon, title, text }: Props = $props();
</script>

<div class="soon">
  <div class="art"><Icon name={icon} size={26} /></div>
  <h3>{title}</h3>
  <p>{text}</p>
</div>

<style>
  .soon {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 8px;
    padding: 36px 18px;
    color: var(--muted);
  }
  .art {
    width: 58px;
    height: 58px;
    border-radius: 16px;
    display: grid;
    place-items: center;
    background: var(--accent-soft);
    color: var(--accent);
    border: 1px solid rgba(255, 180, 84, 0.28);
  }
  h3 {
    margin: 4px 0 0;
    font-size: 14px;
    color: var(--text);
  }
  p {
    margin: 0;
    font-size: 12px;
    max-width: 230px;
  }
</style>
