<!--
  DiceTray — draws the dice of one roll as small 3D solids that tumble in from
  the left and land on their numbers. It plays once, when mounted, so key it by
  roll to play again. It's decoration: the result must also be given as text.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { Roll } from "#lib/dice.ts";
  import {
    ROLL_MS,
    STAGGER_MS,
    cross,
    dot,
    motionAt,
    randomThrow,
    trayDice,
    visibleFaces,
    type Face,
    type Vec3,
  } from "#lib/dice-3d.ts";

  interface Props {
    roll: Roll;
    /** False shows the dice already landed. Read once, on mount. */
    animate?: boolean;
    onsettle?: () => void;
  }

  let { roll, animate = false, onsettle }: Props = $props();

  const WIDTH = 240;
  const HEIGHT = 96;
  const MAX_RADIUS = 38;
  const LIGHT: Vec3 = [-0.35, 0.8, 0.49];

  let tray = $derived(trayDice(roll));
  let throws = $derived(tray.shown.map(() => randomThrow()));
  let elapsed = $state(untrack(() => (animate ? 0 : Infinity)));
  let settled = $derived(elapsed >= ROLL_MS + STAGGER_MS * (tray.shown.length - 1));

  let drawn = $derived.by(() => {
    const slot = WIDTH / tray.shown.length;
    const radius = Math.min(MAX_RADIUS, slot * 0.46);
    const ground = HEIGHT / 2 + radius * 0.95;
    return tray.shown.map((die, i) => {
      const { away, height } = motionAt((elapsed - i * STAGGER_MS) / ROLL_MS);
      const restX = WIDTH / 2 + (i - (tray.shown.length - 1) / 2) * Math.min(slot, MAX_RADIUS * 2.3);
      const litAtRest = dot(die.landed.normal, LIGHT);
      const faces = visibleFaces(die, throws[i], away);
      const depth = Math.max(...faces.flatMap((face) => face.vertices.map(([, y]) => -y)));
      return {
        x: restX - away * (restX + radius),
        y: ground - (depth + height * 0.6) * radius,
        ground,
        radius,
        height,
        dropped: settled && !die.kept,
        faces: faces.map((face) => ({
          value: face.value,
          points: face.vertices.map(([x, y]) => `${x * radius},${-y * radius}`).join(" "),
          fill: shade(dot(face.normal, LIGHT) - litAtRest),
          label: die.label(face.value),
          fontSize: die.numeral * radius,
          matrix: numeralMatrix(face, radius),
        })),
      };
    });
  });

  /** Lighting is relative to the landed face, which so rests at the plain, readable accent. */
  function shade(light: number): string {
    const amount = Math.min(Math.abs(light) * 45, 55).toFixed(1);
    return `color-mix(in oklab, var(--accent), ${light > 0 ? "white" : "black"} ${amount}%)`;
  }

  function numeralMatrix({ up, normal, centre }: Face, radius: number): string {
    const right = cross(up, normal);
    return `matrix(${right[0]} ${-right[1]} ${-up[0]} ${up[1]} ${centre[0] * radius} ${-centre[1] * radius})`;
  }

  onMount(() => {
    if (!animate) return;
    let start: number | undefined;
    let request = requestAnimationFrame(function step(now) {
      start ??= now;
      elapsed = now - start;
      if (settled) onsettle?.();
      else request = requestAnimationFrame(step);
    });
    return () => cancelAnimationFrame(request);
  });
</script>

<div class="tray" aria-hidden="true">
  <svg viewBox="0 0 {WIDTH} {HEIGHT}">
    {#each drawn as die, i (i)}
      <ellipse
        class="shadow"
        cx={die.x}
        cy={die.ground}
        rx={die.radius * (0.75 - die.height * 0.3)}
        ry={die.radius * 0.12}
      />
      <g class="die" class:dropped={die.dropped} transform="translate({die.x} {die.y})">
        {#each die.faces as face (face.value)}
          <polygon points={face.points} style:fill={face.fill} />
          <text
            dy="0.35em"
            transform={face.matrix}
            font-size={face.fontSize}
            class:underlined={face.label === "6" || face.label === "9"}>{face.label}</text
          >
        {/each}
      </g>
    {/each}
  </svg>
  {#if tray.hidden > 0 && settled}
    <span class="more">+{tray.hidden} more</span>
  {/if}
</div>

<style>
  .tray {
    position: relative;
    width: 100%;
  }

  svg {
    display: block;
    width: 100%;
    overflow: visible;
  }

  .shadow {
    fill: var(--die-shadow);
  }

  .die {
    transition: opacity var(--duration-colour) var(--ease-out);
  }

  .dropped {
    opacity: 0.35;
  }

  polygon {
    stroke: color-mix(in oklab, var(--accent), black 30%);
    stroke-width: 1;
    stroke-linejoin: round;
  }

  text {
    fill: var(--on-accent);
    font-family: var(--font-title);
    font-weight: 600;
    text-anchor: middle;
    user-select: none;
  }

  .underlined {
    text-decoration: underline;
  }

  .more {
    position: absolute;
    top: 0;
    right: 0;
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }
</style>
