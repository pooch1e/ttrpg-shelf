/**
 * module-sheet — which module is open in the right-hand sheet, if any. Clicks
 * animate the sheet; keyboard shortcuts, the default, change it instantly.
 */

/** The Add-ons screen opens in the sheet like a module, so it has an ID like one. */
export const ADD_ONS_ID = "add-ons";

interface ModuleSheet {
  openId: string | null;
  animate: boolean;
  /** The module whose settings the Add-ons screen should start with, if any. */
  settingsId: string | null;
}

export const moduleSheet = $state<ModuleSheet>({ openId: null, animate: false, settingsId: null });

/** Opens the module in place of any other, or closes it if it is already open. */
export function toggleModule(id: string, { animate = false } = {}) {
  moduleSheet.animate = animate;
  moduleSheet.settingsId = null;
  moduleSheet.openId = moduleSheet.openId === id ? null : id;
}

/** Replaces the open module with the Add-ons screen, at this module's settings. */
export function showModuleSettings(id: string) {
  Object.assign(moduleSheet, { openId: ADD_ONS_ID, animate: false, settingsId: id });
}
