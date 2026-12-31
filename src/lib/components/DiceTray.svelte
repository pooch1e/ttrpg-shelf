<!--
  DiceTray — shows the dice of one roll facing the camera. Each one spins in
  place, slows onto its number and flashes as it lands. It plays once, when
  mounted, so key it by roll to play again. It's decoration, made for a dark
  background: the result must also be given as text.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { Roll } from "#lib/dice.ts";
  import { ROLL_MS, STAGGER_MS, randomThrow, spinLeft, trayDice } from "#lib/dice-3d.ts";
  import { paintDie } from "#lib/dice-render.ts";

  interface Props {
    roll: Roll;
    /** False shows the dice already landed. Read once, on mount. */
    animate?: boolean;
    onsettle?: () => void;
  }

  let { roll, animate = false, onsettle }: Props = $props();

  const WIDTH = 240;
  const HEIGHT = 144;
  const PER_ROW = 3;
  const MAX_RADIUS = 56;
  const AFTERGLOW_MS = 450;
  const DROPPED_OPACITY = 0.35;

  let canvas: HTMLCanvasElement;
  let width = $state(0);
  let tray = $derived(trayDice(roll));
  let throws = $derived(tray.shown.map(() => randomThrow()));
  let places = $derived(arrange(tray.shown.length));
  let landsAt = $derived(ROLL_MS + STAGGER_MS * (tray.shown.length - 1));
  let elapsed = $state(untrack(() => (animate ? 0 : Infinity)));

  function arrange(count: number): { x: number; y: number; radius: number }[] {
    const rows = Math.ceil(count / PER_ROW);
    const longest = Math.ceil(count / rows);
    const radius = Math.min(MAX_RADIUS, (WIDTH / longest) * 0.43, (HEIGHT / rows) * 0.44);
    return Array.from({ length: count }, (_, i) => {
      const row = Math.floor(i / longest);
      const inRow = Math.min(longest, count - row * longest);
      return {
        x: WIDTH / 2 + ((i % longest) - (inRow - 1) / 2) * radius * 2.15,
        y: (HEIGHT / rows) * (row + 0.5),
        radius,
      };
    });
  }

  $effect(() => {
    const ctx = canvas.getContext("2d");
    if (!ctx || !width) return;
    const pixels = Math.round(width * devicePixelRatio);
    const scale = pixels / WIDTH;
    if (canvas.width !== pixels) {
      canvas.width = pixels;
      canvas.height = Math.round(HEIGHT * scale);
    }
    ctx.setTransform(scale, 0, 0, scale, 0, 0);
    ctx.clearRect(0, 0, WIDTH, HEIGHT);

    const landed = Math.min(Math.max((elapsed - landsAt) / AFTERGLOW_MS, 0), 1);
    tray.shown.forEach((die, i) => {
      const since = elapsed - i * STAGGER_MS;
      paintDie(ctx, die, throws[i], {
        ...places[i],
        left: spinLeft(since / ROLL_MS),
        flash: since < ROLL_MS ? 0 : Math.max(1 - (since - ROLL_MS) / AFTERGLOW_MS, 0),
        opacity: die.kept ? 1 : 1 - (1 - DROPPED_OPACITY) * landed,
      });
    });
  });

  onMount(() => {
    if (!animate) return;
    let start: number | undefined;
    let announced = false;
    let request = requestAnimationFrame(function step(now) {
      start ??= now;
      elapsed = now - start;
      if (elapsed >= landsAt && !announced) {
        announced = true;
        onsettle?.();
      }
      if (elapsed < landsAt + AFTERGLOW_MS) request = requestAnimationFrame(step);
    });
    return () => cancelAnimationFrame(request);
  });
</script>

<div class="tray" aria-hidden="true" bind:clientWidth={width}>
  <canvas bind:this={canvas} style:aspect-ratio="{WIDTH} / {HEIGHT}"></canvas>
  {#if tray.hidden > 0 && elapsed >= landsAt}
    <span class="more">+{tray.hidden} more</span>
  {/if}
</div>

<style>
  .tray {
    position: relative;
    width: 100%;
  }

  canvas {
    display: block;
    width: 100%;
  }

  .more {
    position: absolute;
    top: calc(100% + var(--space-3));
    right: var(--space-2);
    color: var(--stage-text-2);
    font-size: var(--fs-smaller);
  }
</style>
