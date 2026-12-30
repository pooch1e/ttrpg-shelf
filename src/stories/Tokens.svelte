<!--
  Tokens — shows every design token by reading tokens.css itself, so the page
  can't fall out of date. Each colour appears in both themes.
-->
<script lang="ts">
  import css from "#lib/styles/tokens.css?raw";

  interface Token {
    name: string;
    value: string;
  }

  const GROUPS: { title: string; prefixes: string[]; kind: "colour" | "size" | "type" | "radius" | "shadow" | "text" }[] = [
    { title: "Surfaces", prefixes: ["bg-"], kind: "colour" },
    { title: "States", prefixes: ["hover", "row-selected", "btn-"], kind: "colour" },
    { title: "Text", prefixes: ["text"], kind: "colour" },
    { title: "Lines", prefixes: ["line"], kind: "colour" },
    { title: "Accent", prefixes: ["accent", "on-accent"], kind: "colour" },
    { title: "Danger and toasts", prefixes: ["danger", "toast"], kind: "colour" },
    { title: "Dice stage", prefixes: ["stage-"], kind: "colour" },
    { title: "Tags", prefixes: ["tag-"], kind: "colour" },
    { title: "Type", prefixes: ["fs-"], kind: "type" },
    { title: "Spacing", prefixes: ["space-"], kind: "size" },
    {
      title: "Sizes",
      prefixes: ["control-", "icon-button-", "row-height", "row-indent", "table-row-", "bar-height", "sheet-width"],
      kind: "size",
    },
    { title: "Corners", prefixes: ["radius-"], kind: "radius" },
    { title: "Shadows and focus", prefixes: ["shadow-", "focus-"], kind: "shadow" },
    { title: "Layers, motion and line height", prefixes: ["layer-", "duration-", "ease-", "lh-"], kind: "text" },
  ];

  // Swatches use the value itself: the build settles light-dark() variables at
  // the root, so var() would show the current theme's colour in both halves.
  const tokens: Token[] = [...css.matchAll(/--([\w-]+):\s*([^;]+);/g)].map(([, name, value]) => ({
    name,
    value: value.replace(/\s+/g, " ").trim(),
  }));
  const inGroup = (prefixes: string[]) => tokens.filter((t) => prefixes.some((p) => t.name.startsWith(p)));
</script>

{#each GROUPS as { title, prefixes, kind } (title)}
  <section>
    <h2>{title}</h2>
    <ul class={kind}>
      {#each inGroup(prefixes) as token (token.name)}
        <li>
          {#if kind === "colour"}
            <span class="pair">
              <span class="swatch light"><i style:background={token.value}></i></span>
              <span class="swatch dark"><i style:background={token.value}></i></span>
            </span>
          {:else if kind === "size"}
            <span class="bar" style:width={`var(--${token.name})`}></span>
          {:else if kind === "type"}
            <span class="sample" style:font-size={`var(--${token.name})`}>The Drowned Archive</span>
          {:else if kind === "radius"}
            <span class="corner" style:border-top-left-radius={`var(--${token.name})`}></span>
          {:else if kind === "shadow"}
            <span class="raised" style:box-shadow={`var(--${token.name})`}></span>
          {/if}
          <code>--{token.name}</code>
          <span class="value">{token.value.replace(/^light-dark\((.*)\)$/, "$1")}</span>
        </li>
      {/each}
    </ul>
  </section>
{/each}

<style>
  h2 {
    margin: var(--space-6) 0 var(--space-3);
    font-size: var(--fs-medium);
    font-weight: 600;
  }

  ul {
    display: grid;
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .colour,
  .radius {
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
  }

  li {
    display: grid;
    gap: 3px;
    justify-items: start;
  }

  .colour li {
    grid-template-columns: auto minmax(0, 1fr);
    column-gap: var(--space-3);
  }

  .pair {
    display: flex;
    grid-row: span 2;
  }

  .swatch {
    display: grid;
    width: 38px;
    height: 38px;
    border: 1px solid var(--line-strong);
  }

  .light {
    border-radius: var(--radius-m) 0 0 var(--radius-m);
    background: #ffffff;
    color-scheme: light;
  }

  .dark {
    border-left: none;
    border-radius: 0 var(--radius-m) var(--radius-m) 0;
    background: #1c1c1c;
    color-scheme: dark;
  }

  code {
    font: 500 var(--fs-smaller) ui-monospace, Menlo, monospace;
  }

  .value {
    color: var(--text-2);
    font-size: var(--fs-smaller);
    overflow-wrap: anywhere;
  }

  .bar {
    height: 12px;
    background: var(--accent);
  }

  .sample {
    line-height: var(--lh-title);
  }

  .corner {
    width: 48px;
    height: 40px;
    border: solid var(--accent-text);
    border-width: 2px 0 0 2px;
  }

  .raised {
    width: 120px;
    height: 56px;
    margin: var(--space-3) var(--space-3) var(--space-4);
    border-radius: var(--radius-m);
    background: var(--bg-page);
  }
</style>
