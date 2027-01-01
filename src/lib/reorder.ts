/**
 * reorder — moves an item of a list up or down one place at a time.
 */

/** Up the list, or down it. */
export type Step = -1 | 1;

/** Whether there's a place for the item to move to. */
export function canStep(items: unknown[], index: number, step: Step): boolean {
  const destination = index + step;
  return destination >= 0 && destination < items.length;
}

/** A copy of the list with the item swapped with its neighbour, if it has one. */
export function moveByStep<Item>(items: Item[], index: number, step: Step): Item[] {
  if (!canStep(items, index, step)) return items;
  const reordered = [...items];
  [reordered[index], reordered[index + step]] = [items[index + step], items[index]];
  return reordered;
}
