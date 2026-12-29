/**
 * tag-colour — gives every tag a steady colour from its name, so tags are
 * colour-coded without storing anything in the catalogue.
 */

export const TAG_COLOURS = ["gray", "brown", "orange", "yellow", "green", "blue", "purple", "pink", "red"] as const;

export type TagColour = (typeof TAG_COLOURS)[number];

/** The catalogue treats tag names as case-insensitive, so the colour does too. */
export function tagColour(name: string): TagColour {
  let hash = 0x811c9dc5;
  for (const char of name.trim().toLowerCase()) {
    hash = Math.imul(hash ^ char.codePointAt(0)!, 0x01000193) >>> 0;
  }
  return TAG_COLOURS[((hash ^ (hash >>> 15)) >>> 0) % TAG_COLOURS.length];
}
