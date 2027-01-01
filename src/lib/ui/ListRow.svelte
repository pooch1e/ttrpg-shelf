<!--
  ListRow — one item of a list that opens when pressed: its title, a second
  line of detail, and optionally a short fact on the right. Long text is cut
  short, since opening the item shows it in full. Put it in a list element.
-->
<script lang="ts">
  interface Props {
    title: string;
    detail: string;
    fact?: string;
    onopen: () => void;
  }

  let { title, detail, fact, onopen }: Props = $props();
</script>

<li>
  <button type="button" onclick={onopen}>
    <span class="title">{title}</span>
    {#if fact}<span class="fact">{fact}</span>{/if}
    <span class="detail">{detail}</span>
  </button>
</li>

<style>
  li {
    /* The padding hangs outside the list, so text lines up with what's above it. */
    margin: 0 calc(-1 * var(--space-2));
    list-style: none;
  }

  button {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--space-0) var(--space-2);
    width: 100%;
    padding: 6px var(--space-2);
    border: none;
    border-radius: var(--radius-m);
    background: none;
    text-align: left;
    cursor: pointer;
  }

  button:hover {
    background: var(--hover);
  }

  button:focus-visible {
    box-shadow: var(--focus-ring-inset);
  }

  .title {
    font-weight: 500;
  }

  .fact,
  .detail {
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }

  .detail {
    grid-column: 1 / -1;
  }

  .title,
  .detail {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
