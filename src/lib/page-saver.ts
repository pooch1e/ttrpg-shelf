/**
 * page-saver — remembers the page being read, once scrolling settles rather
 * than for every page that goes by.
 */
export function createPageSaver(save: (page: number) => void, delayMs: number) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let unsavedPage: number | null = null;

  /** Saves a page that's still waiting. Call this before the book closes. */
  function saveNow() {
    clearTimeout(timer);
    if (unsavedPage === null) return;
    const page = unsavedPage;
    unsavedPage = null;
    save(page);
  }

  function saveSoon(page: number) {
    unsavedPage = page;
    clearTimeout(timer);
    timer = setTimeout(saveNow, delayMs);
  }

  return { saveSoon, saveNow };
}
