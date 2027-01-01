/**
 * kept — holds one chat per campaign, or one recap per session, for as long as
 * the app runs. Closing the sheet takes its components away but leaves these.
 */
interface Stoppable {
  reply: { stop: () => void };
}

export function createKept<Item extends Stoppable>() {
  const items = new Map<number, Item>();

  return {
    /** Gives back the same item each time, creating it when it's first needed. */
    get(id: number, create: () => Item): Item {
      const item = items.get(id) ?? create();
      items.set(id, item);
      return item;
    },
    /** Stops and drops every item that matches. */
    forget(isForgotten: (id: number, item: Item) => boolean) {
      for (const [id, item] of items) {
        if (!isForgotten(id, item)) continue;
        item.reply.stop();
        items.delete(id);
      }
    },
  };
}
