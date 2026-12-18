/**
 * pdf — loads pdf.js and its viewer component, and opens a book through a
 * range transport so pdf.js fetches only the byte ranges it needs over IPC
 * instead of reading a 300 MB file whole.
 */
import * as pdfjs from "pdfjs-dist";
import workerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import { readBookRange } from "./api";

pdfjs.GlobalWorkerOptions.workerSrc = workerUrl;

/** Bytes per range request; pdf.js's default is 64 KiB. */
const RANGE_CHUNK = 256 * 1024;

class BookRangeTransport extends pdfjs.PDFDataRangeTransport {
  constructor(
    private readonly bookId: string,
    length: number,
  ) {
    super(length, null);
  }

  override requestDataRange(begin: number, end: number) {
    readBookRange(this.bookId, begin, end - begin)
      .then((chunk) => this.onDataRange(begin, chunk))
      .catch((err) => console.error(`range ${begin}-${end} failed`, err));
  }
}

export function openDocument(bookId: string, size: number) {
  return pdfjs.getDocument({
    range: new BookRangeTransport(bookId, size),
    rangeChunkSize: RANGE_CHUNK,
    disableAutoFetch: true,
    disableStream: true,
  });
}

/**
 * The viewer bundle reads pdf.js from `globalThis.pdfjsLib` at import time,
 * so it has to be imported after that global is set.
 */
export async function loadViewer() {
  (globalThis as unknown as { pdfjsLib: typeof pdfjs }).pdfjsLib = pdfjs;
  return import("pdfjs-dist/web/pdf_viewer.mjs");
}

export type OutlineNode = Awaited<ReturnType<pdfjs.PDFDocumentProxy["getOutline"]>>[number];
export type { PDFDocumentProxy } from "pdfjs-dist";
