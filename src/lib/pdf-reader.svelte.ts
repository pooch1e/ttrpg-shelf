/**
 * pdf-reader — one open book: loads it into pdf.js's PDFViewer, follows the
 * page and zoom, and remembers where reading stopped. PDFViewer scrolls
 * continuously and renders only the pages near the viewport.
 */
import type { EventBus, PDFLinkService, PDFViewer } from "pdfjs-dist/web/pdf_viewer.mjs";
import { errorMessage, openBook, setLastPage, type Book } from "#lib/api.ts";
import { createPageSaver } from "#lib/page-saver.ts";
import { loadViewer, openDocument, type OutlineNode } from "#lib/pdf.ts";

const SAVE_DELAY_MS = 800;
const FIT_WIDTH = "page-width";

export function createPdfReader(bookId: string) {
  let viewer: PDFViewer | undefined;
  let linkService: PDFLinkService | undefined;
  let loadingTask: ReturnType<typeof openDocument> | undefined;
  let isClosed = false;

  let book = $state.raw<Book | null>(null);
  let error = $state<string | null>(null);
  let isLoading = $state(true);
  let pageNumber = $state(1);
  let pageCount = $state(0);
  let scale = $state(1);
  let outline = $state.raw<OutlineNode[]>([]);

  const pageSaver = createPageSaver((page) => {
    setLastPage(bookId, page).catch((failure) => console.error("saving page failed", failure));
  }, SAVE_DELAY_MS);

  function fitWidth() {
    if (viewer) viewer.currentScaleValue = FIT_WIDTH;
  }

  function goToPage(page: number) {
    if (viewer) viewer.currentPageNumber = page;
  }

  function fail(message: string) {
    error = message;
    isLoading = false;
  }

  function followViewer(eventBus: EventBus, lastPage: number | null) {
    eventBus.on("pagesinit", () => {
      fitWidth();
      if (lastPage && lastPage > 1) goToPage(lastPage);
      isLoading = false;
    });
    eventBus.on("pagechanging", (change: { pageNumber: number }) => {
      pageNumber = change.pageNumber;
      pageSaver.saveSoon(change.pageNumber);
    });
    eventBus.on("scalechanging", (change: { scale: number }) => {
      scale = change.scale;
    });
  }

  async function load(container: HTMLDivElement) {
    const openedBook = await openBook(bookId);
    const { EventBus, PDFLinkService, PDFViewer } = await loadViewer();
    if (isClosed) return;
    book = openedBook;

    const eventBus = new EventBus();
    linkService = new PDFLinkService({ eventBus });
    viewer = new PDFViewer({ container, eventBus, linkService });
    linkService.setViewer(viewer);
    followViewer(eventBus, openedBook.lastPage);

    loadingTask = openDocument(openedBook.id, openedBook.size, (failure) => {
      if (!isClosed && !error) fail(`Couldn't read part of the file: ${errorMessage(failure)}`);
    });
    const pdf = await loadingTask.promise;
    if (isClosed) return;
    pageCount = pdf.numPages;
    viewer.setDocument(pdf);
    linkService.setDocument(pdf);
    outline = (await pdf.getOutline()) ?? [];
  }

  return {
    get book() {
      return book;
    },
    get error() {
      return error;
    },
    get isLoading() {
      return isLoading;
    },
    get pageNumber() {
      return pageNumber;
    },
    get pageCount() {
      return pageCount;
    },
    get scale() {
      return scale;
    },
    /** Empty for a book without one. */
    get outline() {
      return outline;
    },

    goToPage,
    goToOutline({ dest }: OutlineNode) {
      if (dest) linkService?.goToDestination(dest);
    },
    zoomIn: () => viewer?.increaseScale(),
    zoomOut: () => viewer?.decreaseScale(),
    fitWidth,

    /** Shows the book in `container`, which must be absolutely positioned. Returns what closes it. */
    open(container: HTMLDivElement): () => void {
      // The outline arrives after the first fit and narrows the page's space.
      const resizeObserver = new ResizeObserver(() => {
        if (viewer?.currentScaleValue === FIT_WIDTH) fitWidth();
      });
      resizeObserver.observe(container);
      load(container).catch((failure) => {
        if (!isClosed) fail(errorMessage(failure));
      });

      return () => {
        isClosed = true;
        resizeObserver.disconnect();
        pageSaver.saveNow();
        viewer?.setDocument(null as never);
        loadingTask?.destroy();
      };
    },
  };
}
