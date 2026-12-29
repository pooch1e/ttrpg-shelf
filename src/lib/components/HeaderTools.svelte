<!--
  HeaderTools — the theme and dice buttons both views show at the end of their
  header.
-->
<script lang="ts">
  import Dices from "@lucide/svelte/icons/dices";
  import Monitor from "@lucide/svelte/icons/monitor";
  import Moon from "@lucide/svelte/icons/moon";
  import Sun from "@lucide/svelte/icons/sun";
  import { dicePanel, toggleDicePanel } from "$lib/dice-panel.svelte";
  import { cycleTheme, theme } from "$lib/theme.svelte";
  import { IconButton } from "$lib/ui";

  const THEMES = {
    system: { icon: Monitor, label: "Theme: follow the system" },
    light: { icon: Sun, label: "Theme: light" },
    dark: { icon: Moon, label: "Theme: dark" },
  };
</script>

<IconButton {...THEMES[theme.choice]} onclick={cycleTheme} />
<IconButton
  icon={Dices}
  label="Dice roller"
  title="Dice roller (⌘D)"
  aria-pressed={dicePanel.open}
  onclick={() => toggleDicePanel({ animate: true })}
/>
