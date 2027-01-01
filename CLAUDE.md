# Working on Shelf

Read this before changing code. `README.md` says what the app is, `docs/architecture.md` why it's built this way, and `docs/design-system/README.md` how it should look and move.

## Code quality rules

These hold for every change, in Svelte, TypeScript, Rust and tests.

### 1. No file over 200 lines

At 200 lines, stop and find the abstraction. Split by responsibility, not by line count: the new file needs a name that says what it does and a header comment that says why it exists. `part2`, `utils` and `helpers` aren't responsibilities.

- **Svelte:** pull out a component, or move the logic into a `.ts` or `.svelte.ts` module that can be tested without a browser.
- **Rust:** make a submodule. When the tests are what makes a file long, move them to a `tests.rs` beside it.
- Documentation, lock files and generated files are exempt.

When a file has to be split before it can grow, do that first, in a commit that only moves code.

### 2. Red, green, red

1. **Red.** Write the test and run it. Watch it fail because the behaviour is missing, not because of a typo.
2. **Green.** Write the least code that passes.
3. **Red again.** Break the new code on purpose and check that the test notices. Then put it back.

Tidy up once it's green. Work on one behaviour at a time, test through the public interface, and write expected values out by hand rather than calculating them the way the code does. A bug fix starts with a test that reproduces the bug.

Layout can't be tested this way. Give it a story, including one with the worst data someone could plausibly enter (`src/stories/worst-case.ts`).

### 3. SOLID, not STUPID

| Aim for | In this repo |
|---|---|
| **S**ingle responsibility | One reason to change per file. If its header comment needs "and", consider splitting it. |
| **O**pen to extension | A new add-on is an entry in `modules.ts`, not a change to `ModuleFrame`. |
| **L**iskov substitution | A component that wraps a native element accepts that element's attributes and behaves like it. |
| **I**nterface segregation | Pass a component the values it uses, not a whole object it reads one field from. |
| **D**ependency inversion | Rules such as turn order are pure functions. Databases, clocks and dice are passed in. |

Avoid **S**ingletons beyond the few shared stores, **T**ight coupling, **U**ntestable code, **P**remature optimisation, **I**ndescriptive names and **D**uplication. The second copy of something is a prompt to share it.

### 4. Names you can read aloud

Spell it out: `campaign`, not `c`; `error`, not `err`; `catalogue`, not `cat`; `titleInput`, not `titleEl`. This includes callback parameters and tests.

- Booleans read as a statement: `isLoaded`, `canMoveUp`.
- Functions start with a verb, and say what they do rather than how.
- Only `id`, `index` and the names a library's own documentation uses (`conn`, `stmt`, `tx`, `params`) may be short.

## Checks

Run all of these before pushing:

```sh
npm test
npm run check
npm run build
cargo test -p shelf-core
cargo test -p shelf-assistant
cargo clippy --workspace --all-targets
```

`npm run check` reports two errors about missing Node types, in `tokens.test.ts` and `vite.config.js`. Anything beyond those is new.

For anything visible, look at it in `npm run storybook` in both themes.

## House style

- Every file starts with a comment that says what it's for.
- Comments and documents are in plain British English. Comments explain why, not what.
- Use the tokens in `src/lib/styles/tokens.css` for every colour, size and duration.
- Migrations are only ever added to the end of the list, never edited.
- Record a decision that would surprise a newcomer in `docs/architecture.md`.
