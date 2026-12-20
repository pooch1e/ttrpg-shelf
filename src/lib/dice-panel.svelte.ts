/**
 * dice-panel — whether the dice roller is open, shared between the layout
 * that renders it and the page headers that toggle it.
 */

export const dicePanel = $state({ open: false });

export function toggleDicePanel() {
  dicePanel.open = !dicePanel.open;
}
