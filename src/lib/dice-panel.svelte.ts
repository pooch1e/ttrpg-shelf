/**
 * dice-panel — whether the dice roller is open, shared between the layout
 * that renders it and the page headers that toggle it. Clicks animate the
 * panel; keyboard shortcuts, the default, change it instantly.
 */

export const dicePanel = $state({ open: false, animate: false });

interface ChangeOptions {
  animate?: boolean;
}

export function toggleDicePanel({ animate = false }: ChangeOptions = {}) {
  dicePanel.animate = animate;
  dicePanel.open = !dicePanel.open;
}

export function closeDicePanel({ animate = false }: ChangeOptions = {}) {
  dicePanel.animate = animate;
  dicePanel.open = false;
}
