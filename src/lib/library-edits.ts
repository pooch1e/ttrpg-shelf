/**
 * library-edits — the changes someone can make to their library from the
 * sidebar, the inspector and the folder list. Deleting asks first.
 */
import {
  addToCollection,
  createCollection,
  deleteCollection,
  deleteTag,
  forgetBook,
  removeFromCollection,
  removeRoot,
  renameCollection,
  renameTag,
  tagBooks,
  untagBooks,
  type Tag,
} from "#lib/api.ts";
import type { CollectionNode } from "#lib/collections.ts";
import { confirmDeleteCollection, confirmDeleteTag, confirmForgetBooks } from "#lib/library-confirmations.ts";
import type { Library } from "#lib/library.svelte.ts";

type EditableLibrary = Pick<Library, "change" | "changeIfConfirmed"> & {
  selection: Pick<Library["selection"], "ids">;
};

export function createLibraryEdits({ selection, change, changeIfConfirmed }: EditableLibrary) {
  const selectedIds = () => [...selection.ids];

  return {
    removeFolder: (id: number) => change(() => removeRoot(id)),

    createCollection: (name: string, parentId: number | null) => change(() => createCollection(name, parentId)),
    renameCollection: (id: number, name: string) => change(() => renameCollection(id, name)),
    deleteCollection: (node: CollectionNode) =>
      changeIfConfirmed(confirmDeleteCollection(node), () => deleteCollection(node.id)),

    renameTag: (id: number, name: string) => change(() => renameTag(id, name)),
    deleteTag: (tag: Tag) => changeIfConfirmed(confirmDeleteTag(tag), () => deleteTag(tag.id)),

    tagSelected: (name: string) => change(() => tagBooks(selectedIds(), name)),
    untagSelected: (tagId: number) => change(() => untagBooks(selectedIds(), tagId)),
    addSelectedTo: (collectionId: number) => change(() => addToCollection(selectedIds(), collectionId)),
    removeSelectedFrom: (collectionId: number) => change(() => removeFromCollection(selectedIds(), collectionId)),
    forgetSelected() {
      // Read now, because the selection can change while the question is open.
      const ids = selectedIds();
      return changeIfConfirmed(confirmForgetBooks(ids.length), () => Promise.all(ids.map(forgetBook)));
    },
  };
}
