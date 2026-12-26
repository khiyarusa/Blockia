<script lang="ts">
  interface Props {
    pixels: number[] | null | undefined;
    size: number;
    display?: number;
    displayHeight?: number;
    radius?: number;
    label?: string;
  }
  let { pixels, size, display = 36, displayHeight, radius = 7, label }: Props = $props();
  let canvas: HTMLCanvasElement | undefined = $state();

  $effect(() => {
    if (!canvas || !pixels) return;
    canvas.width = size;
    canvas.height = size;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const expected = size * size * 4;
    if (pixels.length < expected) {
      ctx.clearRect(0, 0, size, size);
      return;
    }
    const data = new Uint8ClampedArray(expected);
    for (let i = 0; i < expected; i++) data[i] = pixels[i];
    ctx.putImageData(new ImageData(data, size, size), 0, 0);
  });
</script>

<canvas
  bind:this={canvas}
  class="swatch"
  style:width={`${display}px`}
  style:height={`${displayHeight ?? display}px`}
  style:border-radius={`${radius}px`}
  aria-label={label}
  role={label ? 'img' : undefined}
></canvas>

<style>
  .swatch {
    display: block;
    flex: 0 0 auto;
    image-rendering: pixelated;
    background: #0a0e14;
    border: 1px solid var(--border);
  }
</style>
