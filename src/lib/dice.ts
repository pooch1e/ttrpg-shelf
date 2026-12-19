/**
 * dice — parses tabletop dice notation (`2d6+3`, `4d6kh3`, `2d20kl1`, `d%`)
 * and rolls it with unbiased cryptographic randomness. Errors come back as
 * values so the UI can show them inline; limits keep a typo like
 * `1000000d1000000` from freezing the window.
 */

export const LIMITS = {
  inputLength: 100,
  terms: 20,
  dicePerTerm: 100,
  sides: 1000,
  constant: 10_000,
} as const;

/** Returns a uniformly random integer from 1 to `sides`. */
export type Rng = (sides: number) => number;

export type Sign = 1 | -1;

export interface Keep {
  mode: "high" | "low";
  count: number;
}

export type Term =
  | {
      kind: "dice";
      sign: Sign;
      count: number;
      sides: number;
      keep?: Keep;
    }
  | { kind: "constant"; sign: Sign; value: number };

export interface DieResult {
  value: number;
  /** False for dice dropped by keep-highest/lowest. */
  kept: boolean;
}

export interface TermResult {
  term: Term;
  /** Empty for constants. */
  dice: DieResult[];
  /** The term's contribution to the total, sign included. */
  subtotal: number;
}

export interface Roll {
  /** The expression in canonical form, e.g. `4d6kh3 + 2`. */
  expression: string;
  terms: TermResult[];
  total: number;
}

export type Result<T> = { ok: true; value: T } | { ok: false; error: string };

const TERM = /^([+-])?(?:(\d*)d(\d+|%)(?:k([hl])(\d*))?|(\d+))/;

export function parse(input: string): Result<Term[]> {
  if (input.length > LIMITS.inputLength) {
    return fail(`Keep it under ${LIMITS.inputLength} characters.`);
  }
  // Without this, stripping spaces would quietly turn "2d6 3" into a d63.
  if (/\d\s+\d/.test(input)) {
    return fail("Join terms with + or -, like 2d6+3.");
  }
  let rest = input.toLowerCase().replace(/\s+/g, "");
  if (!rest) return fail("Type some dice, like 2d6+3.");

  const terms: Term[] = [];
  while (rest) {
    const match = TERM.exec(rest);
    if (!match || (terms.length > 0 && !match[1])) {
      return fail(`Couldn't read “${rest}”. Try something like 2d6+3.`);
    }
    if (terms.length === LIMITS.terms) return fail(`Use at most ${LIMITS.terms} terms.`);
    const [whole, signText, countText, sidesText, keepMode, keepText, constantText] = match;
    const sign: Sign = signText === "-" ? -1 : 1;

    if (constantText !== undefined) {
      const value = Number(constantText);
      if (value > LIMITS.constant) return fail(`Numbers can be at most ${LIMITS.constant}.`);
      terms.push({ kind: "constant", sign, value });
    } else {
      const count = countText === "" ? 1 : Number(countText);
      const sides = sidesText === "%" ? 100 : Number(sidesText);
      if (count < 1) return fail("Roll at least one die.");
      if (count > LIMITS.dicePerTerm) return fail(`Roll at most ${LIMITS.dicePerTerm} dice at a time.`);
      if (sides < 1) return fail("Dice need at least one side.");
      if (sides > LIMITS.sides) return fail(`Dice can have at most ${LIMITS.sides} sides.`);
      const term: Term = { kind: "dice", sign, count, sides };
      if (keepMode) {
        const keepCount = keepText === "" ? 1 : Number(keepText);
        if (keepCount < 1 || keepCount > count) {
          return fail(`Can only keep between 1 and ${count} of ${count}d${sides}.`);
        }
        term.keep = { mode: keepMode === "h" ? "high" : "low", count: keepCount };
      }
      terms.push(term);
    }
    rest = rest.slice(whole.length);
  }
  return { ok: true, value: terms };
}

export function roll(input: string, rng: Rng = cryptoRng): Result<Roll> {
  const parsed = parse(input);
  if (!parsed.ok) return parsed;

  const terms = parsed.value.map((term): TermResult => {
    if (term.kind === "constant") {
      return { term, dice: [], subtotal: term.sign * term.value };
    }
    const values = Array.from({ length: term.count }, () => rng(term.sides));
    const kept = keptIndices(values, term.keep);
    const dice = values.map((value, i) => ({ value, kept: kept.has(i) }));
    const sum = dice.reduce((total, d) => total + (d.kept ? d.value : 0), 0);
    return { term, dice, subtotal: term.sign * sum };
  });

  return {
    ok: true,
    value: {
      expression: formatExpression(parsed.value),
      terms,
      total: terms.reduce((total, t) => total + t.subtotal, 0),
    },
  };
}

/** Indices of the dice that count; ties go to the earlier die. */
function keptIndices(values: number[], keep: Keep | undefined): Set<number> {
  if (!keep) return new Set(values.keys());
  const order = [...values.keys()].sort((a, b) =>
    keep.mode === "high" ? values[b] - values[a] || a - b : values[a] - values[b] || a - b,
  );
  return new Set(order.slice(0, keep.count));
}

export function formatTerm(term: Term): string {
  if (term.kind === "constant") return String(term.value);
  const keep = term.keep ? `k${term.keep.mode === "high" ? "h" : "l"}${term.keep.count}` : "";
  return `${term.count}d${term.sides}${keep}`;
}

export function formatExpression(terms: Term[]): string {
  return terms
    .map((term, i) => {
      const body = formatTerm(term);
      if (i === 0) return term.sign === -1 ? `-${body}` : body;
      return `${term.sign === -1 ? "-" : "+"} ${body}`;
    })
    .join(" ");
}

/**
 * Draws from `crypto.getRandomValues`, rejecting values above the largest
 * multiple of `sides` so that every face is exactly equally likely (a plain
 * modulo would favour low faces).
 */
export function cryptoRng(sides: number): number {
  const range = 2 ** 32;
  const limit = range - (range % sides);
  const buffer = new Uint32Array(1);
  for (;;) {
    crypto.getRandomValues(buffer);
    if (buffer[0] < limit) return (buffer[0] % sides) + 1;
  }
}

function fail(error: string): { ok: false; error: string } {
  return { ok: false, error };
}
