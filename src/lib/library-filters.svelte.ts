/**
 * library-filters — which books to list and in what order: the view, tags and
 * title text, and the sort. Turns them into a query for the database.
 */
import type { BookQuery, Collection, SortKey, Tag, TagMode } from "./api";
import { loadSort, saveSort } from "./library-sort";
import type { LibraryView } from "./library-view";

/** What the library holds now, to check the filters against. */
interface LibraryContents {
  tags: Pick<Tag, "id">[];
  collections: Pick<Collection, "id">[];
  missingCount: number;
}

export function createLibraryFilters() {
  let view = $state.raw<LibraryView>({ kind: "all" });
  let selectedTags = $state.raw<number[]>([]);
  let tagMode = $state<TagMode>("all");
  let text = $state("");
  let sort = $state<SortKey>(loadSort());

  function isViewGone({ collections, missingCount }: LibraryContents): boolean {
    const shown = view;
    if (shown.kind === "collection") return !collections.some(({ id }) => id === shown.id);
    return shown.kind === "missing" && missingCount === 0;
  }

  return {
    get view() {
      return view;
    },
    set view(chosenView) {
      view = chosenView;
    },
    /** Ids of the tags to filter by. */
    get selectedTags() {
      return selectedTags;
    },
    toggleTag(id: number) {
      selectedTags = selectedTags.includes(id) ? selectedTags.filter((tagId) => tagId !== id) : [...selectedTags, id];
    },
    get tagMode() {
      return tagMode;
    },
    set tagMode(chosenMode) {
      tagMode = chosenMode;
    },
    get text() {
      return text;
    },
    set text(typedText) {
      text = typedText;
    },
    get sort() {
      return sort;
    },
    set sort(chosenSort) {
      sort = chosenSort;
      saveSort(chosenSort);
    },
    /** Whether tags or text narrow down the view. */
    get isFiltering() {
      return selectedTags.length > 0 || text.trim() !== "";
    },
    clear() {
      selectedTags = [];
      text = "";
    },
    get query(): BookQuery {
      return {
        sort,
        text: text.trim() || undefined,
        tags: selectedTags,
        tagMode,
        collection: view.kind === "collection" ? view.id : null,
        missing: view.kind === "missing",
      };
    },
    /** Lets go of tags and a view that no longer exist. Returns whether that changed the query. */
    dropStale(contents: LibraryContents): boolean {
      const existingTags = selectedTags.filter((tagId) => contents.tags.some(({ id }) => id === tagId));
      const isTagGone = existingTags.length < selectedTags.length;
      const mustLeaveView = isViewGone(contents);
      if (isTagGone) selectedTags = existingTags;
      if (mustLeaveView) view = { kind: "all" };
      return isTagGone || mustLeaveView;
    },
  };
}
