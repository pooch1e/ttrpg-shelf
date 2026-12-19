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

/** Must stay at or below `MAX_RANGE_BYTES` in `src-tauri/src/commands.rs`. */
const MAX_READ = 16 * 1024 * 1024;

/**
 * pdf.js merges adjacent missing chunks into one request, so a large page
 * image can ask for more than one IPC read allows. The pieces are joined and
 * delivered in a single `onDataRange`, because pdf.js matches each reply to a
 * request by its start offset.
 */
async function readSpan(bookId: string, begin: number, end: number) {
  const pieces: Promise<Uint8Array>[] = [];
  for (let offset = begin; offset < end; offset += MAX_READ) {
    pieces.push(readBookRange(bookId, offset, Math.min(MAX_READ, end - offset)));
  }
  const parts = await Promise.all(pieces);
  if (parts.length === 1) return parts[0];
  const joined = new Uint8Array(end - begin);
  let at = 0;
  for (const part of parts) {
    joined.set(part, at);
    at += part.length;
  }
  return joined;
}

class BookRangeTransport extends pdfjs.PDFDataRangeTransport {
  constructor(
    private readonly bookId: string,
    length: number,
    private readonly onError: (err: unknown) => void,
  ) {
    super(length, null);
  }

  override requestDataRange(begin: number, end: number) {
    readSpan(this.bookId, begin, end)
      .then((chunk) => this.onDataRange(begin, chunk))
      .catch(this.onError);
  }
}

/**
 * `onError` fires if a byte range can't be read. pdf.js has no failure path
 * for range transports, so without it the reader would wait forever.
 */
export function openDocument(bookId: string, size: number, onError: (err: unknown) => void) {
  return pdfjs.getDocument({
    range: new BookRangeTransport(bookId, size, onError),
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
