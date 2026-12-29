/**
 * module-sheet — which module is open in the right-hand sheet, if any. Clicks
 * animate the sheet; keyboard shortcuts, the default, change it instantly.
 */

export const moduleSheet = $state<{ openId: string | null; animate: boolean }>({ openId: null, animate: false });

/** Opens the module in place of any other, or closes it if it is already open. */
export function toggleModule(id: string, { animate = false } = {}) {
  moduleSheet.animate = animate;
  moduleSheet.openId = moduleSheet.openId === id ? null : id;
}
