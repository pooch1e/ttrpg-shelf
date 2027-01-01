/**
 * row-selection — which rows of a list are selected, with the clicks people
 * know from file managers: ⌘ or Ctrl adds or removes one, and Shift selects a
 * range. The list's ids are passed in each time, since it can change.
 */
type ClickKeys = Pick<MouseEvent, "shiftKey" | "metaKey" | "ctrlKey">;

export function createRowSelection() {
  let ids = $state.raw<ReadonlySet<string>>(new Set());
  /** Where a Shift-click's range starts: the last row clicked without Shift. */
  let rangeStart: number | null = null;

  function toggle(rowIds: string[], index: number) {
    const changedIds = new Set(ids);
    if (!changedIds.delete(rowIds[index])) changedIds.add(rowIds[index]);
    ids = changedIds;
    rangeStart = index;
  }

  function click(rowIds: string[], index: number, { shiftKey, metaKey, ctrlKey }: ClickKeys) {
    if (shiftKey && rangeStart !== null) {
      ids = new Set(rowIds.slice(Math.min(rangeStart, index), Math.max(rangeStart, index) + 1));
      return;
    }
    if (metaKey || ctrlKey) {
      toggle(rowIds, index);
      return;
    }
    const isOnlyOneSelected = ids.size === 1 && ids.has(rowIds[index]);
    ids = new Set(isOnlyOneSelected ? [] : [rowIds[index]]);
    rangeStart = index;
  }

  return {
    get ids() {
      return ids;
    },
    click,
    toggle,
    /** Selects every row, or clears the selection if they all are already. */
    toggleAll(rowIds: string[]) {
      ids = new Set(ids.size === rowIds.length ? [] : rowIds);
    },
    clear() {
      ids = new Set();
    },
    /** Lets go of rows that aren't listed any more. */
    keepOnly(rowIds: string[]) {
      const listedIds = new Set(rowIds);
      if ([...ids].some((id) => !listedIds.has(id))) ids = new Set([...ids].filter((id) => listedIds.has(id)));
    },
  };
}
