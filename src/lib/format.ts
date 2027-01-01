/**
 * format — human-readable file sizes and dates for the library list.
 */

const UNITS = ["B", "KB", "MB", "GB"];

export function formatSize(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit++;
  }
  return `${value < 10 && unit > 0 ? value.toFixed(1) : Math.round(value)} ${UNITS[unit]}`;
}

const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: "medium" });

export function formatDate(unixSeconds: number | null): string {
  return unixSeconds == null ? "—" : dateFormat.format(new Date(unixSeconds * 1000));
}

/** Formats a YYYY-MM-DD day. Parsed by hand, because Date reads that form as UTC. */
export function formatDay(day: string): string {
  const [year, month, date] = day.split("-").map(Number);
  return dateFormat.format(new Date(year, month - 1, date));
}

export function plural(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? "" : "s"}`;
}
