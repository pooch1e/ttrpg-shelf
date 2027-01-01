/**
 * library-view — which part of the library is showing: everything, one
 * collection, or the books whose files are missing.
 */
export type LibraryView = { kind: "all" } | { kind: "collection"; id: number } | { kind: "missing" };
