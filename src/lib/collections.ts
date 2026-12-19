/**
 * collections — turns the flat collection list from the backend into a tree
 * for the sidebar, and gives each collection its full path for pickers.
 */
import type { Collection } from "./api";

export interface CollectionNode extends Collection {
  children: CollectionNode[];
  /** Present books in this collection and everything nested inside it. */
  totalBooks: number;
}

export function buildTree(collections: Collection[]): CollectionNode[] {
  const nodes = new Map<number, CollectionNode>(
    collections.map((c) => [c.id, { ...c, children: [], totalBooks: c.bookCount }]),
  );
  const roots: CollectionNode[] = [];
  for (const node of nodes.values()) {
    const parent = node.parentId == null ? undefined : nodes.get(node.parentId);
    (parent ? parent.children : roots).push(node);
  }
  const total = (node: CollectionNode): number =>
    (node.totalBooks = node.bookCount + node.children.reduce((sum, c) => sum + total(c), 0));
  roots.forEach(total);
  return roots;
}

/** Each collection's id mapped to its path, e.g. "Library / Mothership". */
export function collectionPaths(collections: Collection[]): Map<number, string> {
  const byId = new Map(collections.map((c) => [c.id, c]));
  const paths = new Map<number, string>();
  const pathOf = (c: Collection, seen = new Set<number>()): string => {
    const cached = paths.get(c.id);
    if (cached) return cached;
    const parent = c.parentId == null ? undefined : byId.get(c.parentId);
    // The backend refuses cycles; `seen` only guards against a corrupt database.
    const path =
      parent && !seen.has(parent.id)
        ? `${pathOf(parent, seen.add(c.id))} / ${c.name}`
        : c.name;
    paths.set(c.id, path);
    return path;
  };
  collections.forEach((c) => pathOf(c));
  return paths;
}

/** The ids of a collection and all of its descendants. */
export function subtreeIds(collections: Collection[], rootId: number): Set<number> {
  const ids = new Set([rootId]);
  let grew = true;
  while (grew) {
    grew = false;
    for (const c of collections) {
      if (c.parentId != null && ids.has(c.parentId) && !ids.has(c.id)) {
        ids.add(c.id);
        grew = true;
      }
    }
  }
  return ids;
}
