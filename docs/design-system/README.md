# Shelf design system

Shelf's look is built on [Obsidian](https://obsidian.md)'s, with tag colours from [Notion](https://www.notion.com) and Shelf's own rust accent. Shelf is a personal learning project with no commercial use, and isn't affiliated with either company.

## Where things are

| What | Where |
|---|---|
| Tokens | [`src/lib/styles/tokens.css`](../../src/lib/styles/tokens.css) |
| Components | [`src/lib/ui`](../../src/lib/ui), each with its stories beside it |
| Component library | `npm run storybook`, then open <http://localhost:6006> |
| Comparison of the two systems | [`comparison/`](comparison/), shown in Storybook under **Design system / Comparison** |
| Research, with a source for every value | [Obsidian](../research/obsidian-design-system.md), [Notion](../research/notion-design-system.md) |

## Principles

1. **Neutral surfaces, one accent.** Greys do the layout. Rust marks the main action, checked boxes and switches, selection, focus and filters that are on.
2. **States are washes.** Hover and the open row share one faint overlay, so they work on any surface.
3. **Flat.** Panes sit side by side with a line between them. Nothing covers the page except a toast.
4. **Dense and regular.** 30px controls, 25px sidebar rows, 30px table rows, 40px bars.
5. **Readable everywhere.** Text meets WCAG AA (4.5:1) and focus rings and checkboxes 3:1, in both themes. `tokens.test.ts` checks this.
6. **Motion answers a press.** Buttons shrink slightly when pressed. Rows never animate, and neither does anything opened from the keyboard. Dice are the one flourish: they spin for just over a second before the result shows, and land at once with reduced motion.

## What came from where

| Part | Source | What Shelf changed |
|---|---|---|
| Surfaces, text, lines | Obsidian | Faint text is darker (`#6d6d6d` / `#999999`), and checkbox edges are stronger |
| Type, spacing, sizes, radii | Obsidian | Titles use the system font. They have their own token, `--font-title`, so a serif is a one-line change |
| Sidebar tree, indent guides, counts | Obsidian | Counts use the muted colour, not the faint one |
| Tools that appear on hover | Notion | No fade |
| Tags | Notion's nine colours | The colour comes from the tag's name, so nothing is stored. Dark gray and yellow are slightly fainter so they stay readable on a selected row |
| Book table | Obsidian's database rows | Whole-row selection, as in Notion, and a hover colour |
| Inspector | Obsidian's properties sidebar | Tag and collection chips |
| Reader toolbar and outline | Obsidian's PDF viewer | Keeps the zoom percentage and the book title |
| Buttons | Obsidian | A hover colour, which Obsidian doesn't have on macOS |
| Modules | Obsidian's right sidebar and its corner button | One button per module that's turned on. In windows under 1300px, an open module takes the inspector's place until it closes |
| Focus ring | Notion's gap-and-ring shape | Rust |
| Toasts | Notion's colours, Obsidian's 4 seconds and pause on hover | Shown bottom right. Problems use a callout that stays |
| Accent | Shelf | None. Neither system's own accent passes contrast on buttons |
| All/Any toggle, missing books, partly applied tags, dice total | Shelf | Neither system has these |
| Icons | [Lucide](https://lucide.dev), which Obsidian uses | None |

## Themes

Every colour is a `light-dark()` pair and follows the system setting. The theme button in the header switches between system, light and dark, and the choice is remembered.

## The dice stage

The dice roller's result card departs from the neutral palette on purpose. It takes its mood from Baldur's Gate 3: smoky violet glass dice, a gold hairline and serif numerals. It stays dark in both themes, so text on it uses `--stage-text` and `--stage-text-2`. Setting `color-scheme: dark` on the card wouldn't work, because the build settles `light-dark()` at the root. The glass colours are in `src/lib/dice-render.ts`, since they are mixed for each facet.

## Modules

Add-ons such as the dice roller are modules. To add one, write its content as a component and list it in [`src/lib/modules.ts`](../../src/lib/modules.ts) with a title, a one-line description, an icon and a ⌘ shortcut. `ModuleFrame` supplies the button, the sheet, the heading, Escape to close and the animation.

The Add-ons screen lists every module with a switch. A module is on by default; set `startsOff` if it needs setting up first. Give it a `settings` component to show its settings there, which also works while the module is off. Modules' buttons sit to the left of the Add-ons and theme buttons, so those two don't move when a module is turned on or off.

Editors and the initiative tracker show problems at the bottom, with `StickyProblem`. There they don't push down what's being used, and they stay in view while it scrolls. For the same reason, a button that has nothing to do is disabled rather than removed.

## Sources

- **Obsidian 1.15.1:** `app.css`, read from the installed app (SHA-256 `1bca212a…4895`), and the [developer docs](https://docs.obsidian.md/Reference/CSS+variables/CSS+variables).
- **Notion 23.13:** the public web app's stylesheets and scripts, and Notion's own help and developer pages. Notion publishes no token reference.

Both were read on 29 December 2026. The research notes give the selector, file or page behind each value, and list what couldn't be confirmed. Shelf's repo has values and citations only. It doesn't include either app's stylesheets, icons or fonts.

## Adding to it

- Use tokens for every colour, size and duration. If one is missing, add it to `tokens.css`, and to `tokens.test.ts` if text sits on it.
- Give each component a story for every state, and check it in both themes with the switch in Storybook's toolbar.
- Prefer native elements, such as `select` and `input type="checkbox"`. They keep keyboard and screen reader support.
