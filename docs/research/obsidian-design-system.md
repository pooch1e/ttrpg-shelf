# Obsidian design system: resolved reference

Research input for the ttrpg-shelf redesign. It feeds a side-by-side page that re-renders this app in Obsidian's tokens, so the values matter more than the prose.

- **App version read:** Obsidian **1.15.1** (`~/Library/Application Support/obsidian/obsidian-1.15.1.asar`, `package.json` → `"version": "1.15.1"`). This is newer than the bundled `obsidian.asar` (1.8.4) in `/Applications/Obsidian.app`, which was not used for values.
- **Shell it runs in here:** Electron 33.3.2 / Chrome 130 (string in the app's `Electron Framework` binary). This matters for `corner-shape`, below.
- **`app.css` SHA-256:** `1bca212a6bd589fbfbbb8db28b6274524e79de8d20a455e3b25ad69b358e4895`
- **Date read:** 2026-12-29

## How to read this

**Sources**

| Tag | Source |
|---|---|
| **[css]** | `app.css` from 1.15.1. Cited by selector, because the shipped file is minified to one line. |
| **[js]** | `app.js` from 1.15.1, read as text and never run. |
| **[docs]** | Official docs at commit [`cf4de82`](https://github.com/obsidianmd/obsidian-developer-docs/tree/cf4de82a8744f4105f93f00e007988d3b1de2e53/en/Reference/CSS%20variables), published at [docs.obsidian.md](https://docs.obsidian.md/Reference/CSS+variables/CSS+variables). |
| **[measured]** | Computed style and box size from headless Chrome, rendering `app.css` (all `url()` removed) over a hand-written static DOM. The class names are Obsidian's; the DOM is a reconstruction. |
| **[inferred]** | Worked out from the rules, not observed. |

**Conventions**

- Values are for **desktop macOS**: the cascade is `:root` → `body` → `.theme-light`/`.theme-dark` → `.mod-macos`. `.mod-macos` has the same specificity as the theme classes and comes later, so it wins. Other platforms are listed only where they differ ([§1.8](#18-what-macos-overrides)).
- `a / b` means light / dark. A single value applies to both.
- Defaults only: no community theme, no custom accent, 16px text size, translucency off (`translucency:!1` [js]).
- Resolved colours were computed by script and compared with Chrome's own computed colours: 706 comparisons, 0 mismatches.
- `app.css` also bundles Mozilla's PDF.js stylesheet (`.dialog .mainContainer`, `--focus-ring-color: #0060df`, `.xfaLayer` and so on). That is **not** Obsidian's design language and is left out.

### Things that will trip you up

1. **Default buttons and selects have no hover change on macOS.** `.mod-macos` sets both `--interactive-normal` and `--interactive-hover` to `--background-modifier-border` (`#e4e4e4` / `#333333`), and sets `--input-shadow` and `--input-shadow-hover` to `none`. Other platforms do have a hover. [css `.mod-macos`]
2. **`corner-shape: superellipse(1.33)` is probably invisible to you.** It is set on macOS for buttons, inputs, rows, menus and modals, but needs [Chrome 139 or Safari 27.3](https://github.com/mdn/browser-compat-data/blob/main/css/properties/corner-shape.json). This Obsidian install runs Chrome 130. Tauri uses the system WebKit, and this Mac is on macOS 26.7.3, so plain `border-radius` is the right rendering for now. [inferred for WebKit; not tested in the app]
3. **Tree rows are full width.** The CSS nests children with a 12px margin, 4px padding and a 1px guide, but the script cancels that on each row (negative `margin-inline-start`, matching `padding-inline-start`, both `!important`). The highlight spans the sidebar; only the text is indented. [js, `coverEl = selfEl`]
4. **Context menus are native on macOS by default** (`nativeMenus: null` becomes `true` when `isMacOS` [js]). The `.menu` values below apply to in-app menus and to users who turn native menus off.
5. **`--notice-shadow`, `--modal-shadow` and `--prompt-input-height` don't do what their names suggest.** `.notice` has no `box-shadow`; `.modal` gets `--shadow-l` from `.modal-container.mod-dim .modal`; the prompt input measures 49px, not 40px, because its 24px vertical padding is taller.
6. **Several default pairs fail WCAG AA.** See [§5](#5-contrast-wcag).

---

## 1. Foundations

### 1.1 Base ramp

[css `.theme-light`, `.theme-dark`]; matches [docs Foundations/Colors].

| Variable | Light | Dark | Defined as |
|---|---|---|---|
| `--color-base-00` | `#ffffff` | `#1c1c1c` | literal |
| `--color-base-05` | `#fcfcfc` | `#212121` | literal |
| `--color-base-10` | `#fafafa` | `#232323` | literal |
| `--color-base-20` | `#f6f6f6` | `#282828` | literal |
| `--color-base-25` | `#efefef` | `#2e2e2e` | literal |
| `--color-base-30` | `#e4e4e4` | `#333333` | literal |
| `--color-base-35` | `#dadada` | `#3f3f3f` | literal |
| `--color-base-40` | `#bdbdbd` | `#555555` | literal |
| `--color-base-50` | `#ababab` | `#666666` | literal |
| `--color-base-60` | `#707070` | `#999999` | literal |
| `--color-base-70` | `#5c5c5c` | `#b3b3b3` | literal |
| `--color-base-100` | `#222222` | `#dadada` | literal |
| `--mono-0` | `#ffffff` | `#000000` | literal |
| `--mono-100` | `#000000` | `#ffffff` | literal |

The ramp is pure neutral grey, and is inverted by role rather than by lightness: `00` is always the content surface and `100` is always the text.

### 1.2 Accent

Inputs, same in both modes [css `body`]: `--accent-h: 258`, `--accent-s: 88%`, `--accent-l: 66%`. A user-chosen accent replaces these three as inline properties on `body` [js `setAccentColor`].

| Variable | Light | Dark | Defined as |
|---|---|---|---|
| `--color-accent` | `#8a5cf5` | `#8a5cf5` | `hsl(var(--accent-h), var(--accent-s), var(--accent-l))` |
| `--color-accent-1` | `#9873f7` | `#a68af9` | `hsl(calc(var(--accent-h) - 1), calc(var(--accent-s) * 1.01), calc(var(--accent-l) * 1.075))` / `hsl(calc(var(--accent-h) - 3), calc(var(--accent-s) * 1.02), calc(var(--accent-l) * 1.15))` |
| `--color-accent-2` | `#a68af9` | `#c5b6fc` | `hsl(calc(var(--accent-h) - 3), calc(var(--accent-s) * 1.02), calc(var(--accent-l) * 1.15))` / `hsl(calc(var(--accent-h) - 5), calc(var(--accent-s) * 1.05), calc(var(--accent-l) * 1.29))` |
| `--interactive-accent` | `#9873f7` | `#8a5cf5` | `var(--color-accent-1)` / `var(--color-accent)` |
| `--interactive-accent-hover` | `#a68af9` | `#a68af9` | `var(--color-accent-2)` / `var(--color-accent-1)` |
| `--text-accent` | `#8a5cf5` | `#a68af9` | `var(--color-accent)` / `var(--color-accent-1)` |
| `--text-accent-hover` | `#a68af9` | `#c5b6fc` | `var(--color-accent-2)` |
| `--text-on-accent` | `#ffffff` | `#ffffff` | literal |
| `--text-on-accent-inverted` | `#000000` | `#000000` | literal |

- **Light:** `accent-1 = hsl(h-1, s×1.01, l×1.075)`, `accent-2 = hsl(h-3, s×1.02, l×1.15)`.
- **Dark:** `accent-1 = hsl(h-3, s×1.02, l×1.15)`, `accent-2 = hsl(h-5, s×1.05, l×1.29)`.
- **The roles swap by mode.** Light fills with `accent-1` and writes with `accent`. Dark fills with `accent` and writes with the lighter `accent-1`. Hover always gets lighter.

To use the ttrpg-shelf accent instead, replace the three HSL inputs and keep the formulas.

### 1.3 Extended colours

[css `.theme-light`, `.theme-dark`]; matches [docs Foundations/Colors].

| Variable | Light | Dark | Defined as |
|---|---|---|---|
| `--color-red` | `#e93147` | `#fb464c` | literal |
| `--color-orange` | `#ec7500` | `#e9973f` | literal |
| `--color-yellow` | `#e0ac00` | `#e0de71` | literal |
| `--color-green` | `#08b94e` | `#44cf6e` | literal |
| `--color-cyan` | `#00bfbc` | `#53dfdd` | literal |
| `--color-blue` | `#086ddd` | `#027aff` | literal |
| `--color-purple` | `#7852ee` | `#a882ff` | literal |
| `--color-pink` | `#d53984` | `#fa99cd` | literal |

### 1.4 Semantic colours

[css `body`, `.theme-*`, `.mod-macos`]

**Backgrounds**

| Variable | Light | Dark | Defined as |
|---|---|---|---|
| `--background-primary` | `#ffffff` | `#1c1c1c` | `var(--color-base-00)` |
| `--background-primary-alt` | `#fafafa` | `#232323` | `var(--color-base-10)` |
| `--background-secondary` | `#f6f6f6` | `#282828` | `var(--color-base-20)` |
| `--background-secondary-alt` | `#fcfcfc` | `#333333` | `var(--color-base-05)` / `var(--color-base-30)` |
| `--background-modifier-form-field` | `#ffffff` | `#2e2e2e` | `var(--color-base-00)` / `var(--color-base-25)` |
| `--background-modifier-form-field-hover` | `#ffffff` | `#2e2e2e` | `var(--background-modifier-form-field)` |
| `--background-modifier-cover` | `rgba(220,220,220,0.4)` | `rgba(10,10,10,0.4)` | literal |
| `--background-modifier-message` | `rgba(0,0,0,0.9)` | `rgba(0,0,0,0.9)` | `color-mix(in oklch, black 90%, transparent)` |
| `--background-modifier-box-shadow` | `rgba(0,0,0,0.1)` | `rgba(0,0,0,0.3)` | literal |

**Modifiers (state overlays and borders)**

| Variable | Light | Dark | Defined as |
|---|---|---|---|
| `--background-modifier-hover` | `rgba(0,0,0,0.067)` | `rgba(255,255,255,0.067)` | `color-mix(in oklch, var(--mono-100) 6.7%, transparent)` |
| `--background-modifier-active-hover` | `rgba(152,115,247,0.1)` | `rgba(138,92,245,0.1)` | `color-mix(in oklch, var(--interactive-accent) 10%, transparent)` |
| `--background-modifier-border` | `#e4e4e4` | `#333333` | `var(--color-base-30)` |
| `--background-modifier-border-hover` | `#dadada` | `#3f3f3f` | `var(--color-base-35)` |
| `--background-modifier-border-focus` | `#bdbdbd` | `#555555` | `var(--color-base-40)` |
| `--background-modifier-error` | `#e93147` | `#fb464c` | `var(--color-red)` |
| `--background-modifier-error-hover` | `#e93147` | `#fb464c` | `var(--color-red)` |
| `--background-modifier-warning` | `#ec7500` | `#e9973f` | `var(--color-orange)` |
| `--background-modifier-success` | `#08b94e` | `#44cf6e` | `var(--color-green)` |
| `--divider-color` | `#e4e4e4` | `#333333` | `var(--background-modifier-border)` |
| `--divider-color-hover` | `#9873f7` | `#8a5cf5` | `var(--interactive-accent)` |

**Text**

| Variable | Light | Dark | Defined as |
|---|---|---|---|
| `--text-normal` | `#222222` | `#dadada` | `var(--color-base-100)` |
| `--text-muted` | `#5c5c5c` | `#b3b3b3` | `var(--color-base-70)` |
| `--text-faint` | `#ababab` | `#666666` | `var(--color-base-50)` |
| `--text-error` | `#e93147` | `#fb464c` | `var(--color-red)` |
| `--text-warning` | `#ec7500` | `#e9973f` | `var(--color-orange)` |
| `--text-success` | `#08b94e` | `#44cf6e` | `var(--color-green)` |
| `--text-selection` | `rgba(152,115,247,0.2)` | `rgba(138,92,245,0.33)` | `color-mix(in oklch, var(--interactive-accent) 20%, transparent)` / `color-mix(in oklch, var(--interactive-accent) 33%, transparent)` |
| `--highlight-background` | `rgba(224,172,0,0.3)` | `rgba(224,222,113,0.3)` | `var(--text-highlight-bg, var(--highlight-background-yellow))` |
| `--caret-color` | `#222222` | `#dadada` | `var(--text-normal)` |

**Interactive**

| Variable | Light | Dark | Defined as |
|---|---|---|---|
| `--interactive-normal` | `#e4e4e4` | `#333333` | `var(--background-modifier-border)` |
| `--interactive-hover` | `#e4e4e4` | `#333333` | `var(--background-modifier-border)` |
| `--interactive-accent` | `#9873f7` | `#8a5cf5` | `var(--color-accent-1)` / `var(--color-accent)` |
| `--interactive-accent-hover` | `#a68af9` | `#a68af9` | `var(--color-accent-2)` / `var(--color-accent-1)` |

**Flattened overlays.** What the translucent states look like once composited, for pages that need opaque colours [computed]:

| Overlay | On | Light | Dark |
|---|---|---|---|
| `--background-modifier-hover` | `--background-primary` | `#eeeeee` | `#2b2b2b` |
| `--background-modifier-hover` | `--background-secondary` | `#e6e6e6` | `#363636` |
| `--background-modifier-active-hover` | `--background-secondary` | `#ede9f6` | `#322d3d` |
| `--nav-item-background-selected` | `--background-secondary` | `#e6dff6` | `#373047` |
| `--nav-item-background-selected` | `--background-primary` | `#ede7fe` | `#2d263d` |
| `--table-selection` | `--background-primary` | `#f3effe` | `#272232` |
| `--tag-background` | `--background-primary` | `#f5f1fe` | `#272232` |
| `--tag-background` | `--background-secondary` | `#ede9f6` | `#322d3d` |
| `--nav-indentation-guide-color` | `--background-secondary` | `#d8d8d8` | `#424242` |
| `--background-modifier-error` at 10% | `--background-primary` | `#fdeaed` | `#322021` |
| `--background-modifier-error` at 10% | `--background-secondary` | `#f5e2e5` | `#3d2b2c` |

### 1.5 Typography

**Stacks** [css `body`]. The `"??"` family that appears in `--font-interface` and `--font-text` is a deliberate empty placeholder for user and theme overrides; ignore it.

- **UI and text** (`--font-default`): `ui-sans-serif, -apple-system, BlinkMacSystemFont, system-ui, "Segoe UI", "Google Sans Flex", Roboto, "Inter Variable", "Inter", "Apple Color Emoji", "Segoe UI Emoji", "Segoe UI Symbol", sans-serif`
- **Mono** (`--font-monospace-default`): `ui-monospace, SFMono-Regular, "Cascadia Mono", "Roboto Mono", "DejaVu Sans Mono", "Liberation Mono", Menlo, Monaco, "Consolas", "Source Code Pro", monospace`

On macOS both UI and text therefore render in the system font (San Francisco). There is no serif anywhere in the defaults.

**UI size scale** [css `body`]; matches [docs Foundations/Typography].

| Variable | Value | Used for |
|---|---|---|
| `--font-ui-smaller` | 12px | Status bar, tree counts, setting descriptions |
| `--font-ui-small` | 13px | Default control text: buttons, inputs, rows, tabs, menus, tooltips, notices |
| `--font-ui-medium` | 15px | `body` base size, modal title and content, suggestions |
| `--font-ui-large` | 20px | Rare |

**Content sizes:** `--font-text-size` 16px (user setting); `--font-smallest` .8em; `--font-smaller` .875em; `--font-small` .933em. At 16px these are 12.8, 14 and 14.93px.

**Weights:** normal 400, medium 500, semibold 600, bold 700 (full set runs 100-900). `--bold-weight` is `font-weight + 200` = 600.

**Line heights:** `--line-height-normal` 1.5 for documents; `--line-height-tight` 1.3 for all UI (set on `body`).

**Headings** (document content) [css `:root`, `body`, `h1`-`h6`; px measured at a 16px base]

| Level | Size | px | Weight | Line height | Letter spacing |
|---|---|---|---|---|---|
| h1 | 1.618em | 25.89 | 700 | 1.2 | -.015em |
| h2 | 1.462em | 23.39 | 680 | 1.2 | -.011em |
| h3 | 1.318em | 21.09 | 660 | 1.3 | -.008em |
| h4 | 1.188em | 19.01 | 640 | 1.4 | -.005em |
| h5 | 1.076em | 17.22 | 620 | 1.5 | -.002em |
| h6 | 1em | 16 | 600 | 1.5 | 0em |

- Colour, family and style are all `inherit`, so hierarchy comes from size and weight only.
- The 680/660/640/620 steps need a variable font (`@supports (font-variation-settings: normal)`); otherwise h2-h6 are 600.
- **UI section headings are not uppercase.** Setting group headings are 15px/600 in `--text-normal` [css `.setting-item-heading .setting-item-name`]; sidebar nav headings are weight 500 in `--text-normal` [css `--nav-heading-*`]; settings sidebar group titles are 12px/600 in `--text-faint` [css `.vertical-tab-header-group-title`]. Uppercase appears only on tiny labels: `.flair` (10px, 0.05em) and `.nav-file-tag` (9px, 0.05em).

### 1.6 Space, radius, border, icon, layer

[css `body`, `.mod-macos`]

| Scale | Values |
|---|---|
| `--size-2-*` | 1: 2px, 2: 4px, 3: 6px |
| `--size-4-*` | 1: 4px, 2: 8px, 3: 12px, 4: 16px, 5: 20px, 6: 24px, 8: 32px, 9: 36px, 10: 40px, 12: 48px, 16: 64px, 18: 72px |
| `--radius-*` | s: 4px, m: 8px, l: 12px, xl: 24px |
| Control radii | `--button-radius` and `--input-radius` 8px; `--clickable-icon-radius` 8px; `--tab-radius` 8px; `--search-input-radius` 100px; `--modal-radius` 24px |
| Borders | `--border-width` 1px; `--input-border-width-focus` 2px; `--divider-width` 1px (hover 3px) |
| `--input-height` | 30px |
| `--header-height` | 40px |

| Icon | Size | Stroke |
|---|---|---|
| `--icon-xs` | 14px | 2px |
| `--icon-s` | 16px | 2px |
| `--icon-m` (default) | 16px | 2px |
| `--icon-l` | 18px | 1.75px |
| `--icon-xl` | 32px | 1.25px |

- Icons are [Lucide](https://lucide.dev) [docs Foundations/Icons].
- Colour: `--icon-color` `#5c5c5c` / `#b3b3b3`; hover `#5c5c5c` / `#b3b3b3` (unchanged); active `#8a5cf5` / `#a68af9`; focused `#222222` / `#dadada`.
- Opacity does the hover work: `--icon-opacity` .85 → `--icon-opacity-hover` 1.

**Layers:** cover 5, sidedock 10, status bar 15, popover 30, slides 45, modal 50, notice 60, menu 65, tooltip 70, dragged item 80.

### 1.7 Shadow and motion

**Shadows** [css `.theme-light`, `.theme-dark`]

| Variable | Light | Dark | Defined as |
|---|---|---|---|
| `--shadow-s` | `0px 1px 2px rgba(0,0,0,0.028), 0px 3.4px 6.7px rgba(0,0,0,0.042), 0px 15px 30px rgba(0,0,0,0.07)` | `0px 1px 2px rgba(0,0,0,0.121), 0px 3.4px 6.7px rgba(0,0,0,0.179), 0px 15px 30px rgba(0,0,0,0.3)` | literal |
| `--shadow-l` | `0px 1.8px 7.3px rgba(0,0,0,0.071), 0px 6.3px 24.7px rgba(0,0,0,0.112), 0px 15px 30px rgba(0,0,0,0.1)` | `0px 1.8px 7.3px rgba(0,0,0,0.071), 0px 6.3px 24.7px rgba(0,0,0,0.112), 0px 30px 90px rgba(0,0,0,0.2)` | literal |

- `--shadow-s` is used by popovers, menus and tooltips. `--shadow-l` is used by modals and prompts.
- `--shadow-xs` ends in `var(--shadow-edges)`, which only `.theme-light` defines, so it is invalid in default dark mode. It is used for floating mobile UI; don't copy it.
- Main surfaces, toolbars, cards in lists, buttons and inputs have **no** shadow on macOS.

**Duration and easing tokens** [css `body`]

| Token | Value |
|---|---|
| `--anim-duration-superfast` | 70ms |
| `--anim-duration-fast` | .14s |
| `--anim-duration-moderate` | .3s |
| `--anim-duration-slow` | .56s |
| `--anim-motion-smooth` | `cubic-bezier(.45, .05, .55, .95)` |
| `--anim-motion-delay` | `cubic-bezier(.65, .05, .36, 1)` |
| `--anim-motion-jumpy` | `cubic-bezier(.68, -.55, .27, 1.55)` |
| `--anim-motion-swing` | `cubic-bezier(0, .55, .45, 1)` |
| `--anim-motion-spring` | a `linear()` curve; fallback `cubic-bezier(.36, .7, 0, 1)` |

**What moves and what doesn't**

| Element | Motion | Source |
|---|---|---|
| Buttons, dropdowns | **None** (`--button-transition` and `--dropdown-transition` are `none`) | [css `body`] |
| Tree row hover, active, selected | **None** | [css `.tree-item-self`] |
| Menu items, suggestions | **None** | [css `.menu-item`, `.suggestion-item`] |
| Modal and prompt open | **None on desktop** (`canAnimate()` returns `isPhone`; settings use `isMobile`) | [js] |
| Tooltip | No CSS transition; appears after a 1000ms delay, 8px from its target | [js `Md=1e3`, `s1e=8`] |
| Icon hover | `opacity .14s ease-in-out` | [css `.clickable-icon svg`] |
| Text input hover | `box-shadow`, `border` `.14s ease-in-out` | [css `input:hover`] |
| Collapse chevron | `transform .1s ease-in-out` | [css `.collapse-icon svg.svg-icon`] |
| Toggle | Track `.15s ease-in-out`; thumb `transform .15s`, size `.1s` after `.05s` | [css `.checkbox-container`] |
| Checkbox | `box-shadow .15s ease-in-out` | [css `input[type=checkbox]`] |
| Resize handle | `background-color`, `border-color`, `opacity` `.2s ease-in-out` | [css `.workspace-leaf-resize-handle`] |
| PDF sidebar | `inset-inline-start 275ms`, `--anim-motion-swing` | [css `.pdf-content-container`] |
| Notice | Slides in from `translateX(350px)`, 100ms `ease-in-out` | [js; the timing is the animation helper's default] |

`prefers-reduced-motion` is handled only for one loading icon in `app.css`.

### 1.8 What macOS overrides

Tokens whose macOS value differs from the platform-neutral default. Computed by resolving with and without `.mod-macos`.

| Variable | macOS | Other platforms |
|---|---|---|
| `--button-radius` | `8px` | `5px` |
| `--dropdown-background` | `#e4e4e4` / `#333333` | `#ffffff` / `#333333` |
| `--dropdown-background-hover` | `#e4e4e4` / `#333333` | `#fafafa` / `#3f3f3f` |
| `--flair-background` | `#e4e4e4` / `#333333` | `#ffffff` / `#333333` |
| `--clickable-icon-radius` | `8px` | `4px` |
| `--input-radius` | `8px` | `5px` |
| `--input-icon-inset` | `8px` | `4px` |
| `--modal-radius` | `24px` | `12px` |
| `--scrollbar-thumb-bg` | `#808080` | `rgba(0,0,0,0.1)` / `rgba(255,255,255,0.1)` |
| `--search-input-radius` | `100px` | `5px` |
| `--tab-radius` | `8px` | `4px` |
| `--toggle-width` | `44px` | `40px` |
| `--toggle-radius` | `24px` | `18px` |
| `--toggle-thumb-radius` | `24px` | `18px` |
| `--toggle-thumb-height` | `16px` | `18px` |
| `--toggle-thumb-width` | `26px` | `18px` |
| `--toggle-thumb-opacity-active` | `.6` | `1` |
| `--toggle-s-width` | `36px` | `34px` |
| `--toggle-s-thumb-height` | `12px` | `15px` |
| `--toggle-s-thumb-width` | `20px` | `15px` |
| `--interactive-normal` | `#e4e4e4` / `#333333` | `#ffffff` / `#333333` |
| `--interactive-hover` | `#e4e4e4` / `#333333` | `#fafafa` / `#3f3f3f` |
| `--input-shadow` | `none` | inset/drop shadow set, see `app.css` |
| `--input-shadow-hover` | `none` | inset/drop shadow set, see `app.css` |

---

## 2. Components

Sizes are [measured] unless noted. Colour states are read from the rules [css].

### 2.1 Buttons

[css `button`, `button:not(.clickable-icon)`, `button.mod-*`]

**Shared:** height 30px, padding 4px 12px, radius 8px, 13px/400, no border, no shadow, no transition, `cursor: default`. **Disabled:** opacity .7, `cursor: not-allowed`. **Focus-visible:** `box-shadow: 0 0 0 3px` `#bdbdbd` / `#555555`.

| Variant | Background | Hover | Text |
|---|---|---|---|
| Default | `#e4e4e4` / `#333333` | `#e4e4e4` / `#333333` (no change) | `#222222` / `#dadada` |
| `.mod-cta` | `#9873f7` / `#8a5cf5` | `#a68af9` | `#ffffff` |
| `.mod-warning` | `#e93147` / `#fb464c` | `#e93147` / `#fb464c` (no change) | `#ffffff` |
| `.mod-destructive` | `--background-modifier-error` at 10% | unchanged [see note] | `#e93147` / `#fb464c` |

- There is no `:active` rule on any variant.
- **Note on `.mod-destructive` hover:** the generic `button:hover` rule has the same specificity but comes earlier, so the tint holds. [inferred from the cascade]
- The current API prefers `.mod-destructive`: `setWarning()` now adds `mod-destructive mod-cta`, which is the solid red. [js]
- **Primary CTAs are not bold.** Weight stays 400.

### 2.2 Icon buttons and text-icon buttons

| | `.clickable-icon` | `.text-icon-button` | `.text-icon-button.mod-pill` |
|---|---|---|---|
| Size | 28 × 24px | 24.9px high | 34.9px high |
| Padding | 4px 6px | 4px, gap 4px | 8px 12px, gap 8px |
| Radius | 8px | 8px | 2em (26px) |
| Text | icon only, 16px | 13px/400 | 13px/400 |
| Rest | transparent; `#5c5c5c` / `#b3b3b3`, icon at .85 | transparent; `#5c5c5c` / `#b3b3b3` | transparent; `#222222` / `#dadada`; .5px border `#e4e4e4` / `#333333` |
| Hover | `--background-modifier-hover`; icon at 1 | `--background-modifier-hover`; `#222222` / `#dadada` | border `#dadada` / `#3f3f3f`, plus the base hover fill |
| Pressed or menu open | `#222222` / `#dadada` + hover fill | as hover | as hover |
| `.is-active` | `#8a5cf5` / `#a68af9` on `--background-modifier-active-hover` (accent at 10%) | `#8a5cf5` / `#a68af9`, no fill at rest | |
| Disabled | opacity .4 | opacity .7 | |
| Focus | 3px ring | 2px ring | 3px ring |

Sidebar header toggles are an exception: `.nav-action-button.is-active` uses `#222222` / `#dadada` on the **neutral** hover fill, not the accent. [css]

`.text-icon-button` is what the Bases toolbar uses for Sort, Filter and Properties. It is Obsidian's quietest labelled button.

### 2.3 Text input and search

[css `input[type=text], …`, `.search-input-container`]

| | Text input | Search |
|---|---|---|
| Height | 30px | 30px |
| Padding | 4px 8px | 4px 8px, 30px at the start for the icon |
| Radius | 8px | **100px** (macOS); 5px elsewhere |
| Font | 13px/400 | 13px/400 |
| Background | `#ffffff` / `#2e2e2e` | same |
| Border | 1px `#e4e4e4` / `#333333` | same |
| Hover | border `#dadada` / `#3f3f3f` | same |
| Focus | border `#bdbdbd` / `#555555` plus `0 0 0 2px` of the same colour | same |
| Placeholder | `#ababab` / `#666666` | same |
| Disabled | opacity .5, `not-allowed` | same |

- Focus is **grey, not accent**, and shows on `:focus`, so mouse clicks trigger it too.
- Search icon: 16px, 8px inset, `#5c5c5c` / `#b3b3b3`. Clear button: 13px glyph in a 28 × 30px target, `#5c5c5c` / `#b3b3b3` → `#222222` / `#dadada` on hover.
- No-match state (in-document search): background `--background-modifier-error` at 20%. [css `.document-search-input.mod-no-match`]

### 2.4 Dropdown

[css `select, .combobox-button, .dropdown`] Height 30px, padding 0 31.2px 0 10.4px (2.4em / .8em), radius 8px, 13px/400, line height 1.3, no border, no shadow.

- Background `#e4e4e4` / `#333333`; hover `#e4e4e4` / `#333333` (no change on macOS). Text `#222222` / `#dadada`.
- Double chevron (up and down), 1em wide, .65em inset; stroke black at .9 / white at .6.
- Focus-visible: 3px `#bdbdbd` / `#555555`. Disabled: `not-allowed`; opacity .5 only with `.mod-disabled`.
- **Quiet variant** in search results: 24px high, transparent, 12px, `#5c5c5c` / `#b3b3b3`, hover text `#9873f7` / `#8a5cf5`. [css `.search-results-info .dropdown`] This is the best match for a sort control.

### 2.5 Checkbox

[css `input[type=checkbox]`] 16 × 16px, radius 4px, 1px border `#ababab` / `#666666`, transparent fill, 6px end margin. Inside a modal, 15px.

| State | Value |
|---|---|
| Hover, focus | border `#5c5c5c` / `#b3b3b3` |
| Checked | fill and border `#9873f7` / `#8a5cf5`; tick `#ffffff` / `#1c1c1c` at 65% |
| Checked + hover | fill and border `#a68af9` |
| Indeterminate | `[data-indeterminate=true]`: 10 × 2px bar, `#222222` / `#dadada`, **no fill** |
| Focus-visible | `0 0 0 2px` `#bdbdbd` / `#555555` |
| Disabled | no pointer events; no visual change |

The tick is `--background-primary`, so in dark mode it is near-black on the accent.

### 2.6 Toggle

[css `.checkbox-container`]

| | In a modal | Anywhere else |
|---|---|---|
| Track | 44 × 20px | 36 × 16px |
| Thumb | 26 × 16px | 20 × 12px |
| Inset | 2px | 2px |

Radius 24px. Off `#dadada` / `#3f3f3f`; on `#9873f7` / `#8a5cf5`; thumb `#ffffff`. Inner shadow `inset 0 4px 10px rgba(0,0,0,.07)`. Pressed: the thumb grows and drops to .6 opacity. Focus: 2px outline in the focus grey. Disabled: opacity .5.

### 2.7 Tags and pills

The same data can look very different depending on where it sits:

| | Tag (`a.tag`) | Base pill (`.multi-select-pill`) | Tag in the properties panel | Ordinary list property |
|---|---|---|---|---|
| Background | `rgba(152,115,247,0.1)` / `rgba(138,92,245,0.1)` | transparent | `rgba(152,115,247,0.1)` / `rgba(138,92,245,0.1)` | transparent |
| Text | `#8a5cf5` / `#a68af9` | `#5c5c5c` / `#b3b3b3` | `#8a5cf5` / `#a68af9` | `#222222` / `#dadada` |
| Border | 0 | 1px `#e4e4e4` / `#333333` | 0 | 0 |
| Padding | .25em .65em | .25em .65em | .25em .65em | 0 |
| Radius | 2em | 2em | 2em | 2em (invisible) |
| Font | 14px at 16px text | 13px | 13px | 13px |
| Height | 24px | 22.5px | 20.5px | 16.9px |
| Hover | `rgba(152,115,247,0.2)` / `rgba(138,92,245,0.2)` | text `#222222` / `#dadada`, border `#dadada` / `#3f3f3f` | `rgba(152,115,247,0.2)` / `rgba(138,92,245,0.2)` | text only |
| Remove × | none | 14px, `#ababab` / `#666666` → `#8a5cf5` / `#a68af9` | 14px, tag colour | 14px, `#ababab` / `#666666` |
| Selected (keyboard) | | 1px outer + 1px inner ring, `#bdbdbd` / `#555555` | same | same |

[css `a.tag`, `.multi-select-pill`, `.metadata-property-value .multi-select-pill`, `.metadata-property-value[data-property-type=tags] .multi-select-pill`]

The remove × is always visible. In a multi-select, pills wrap with a 6px gap.

### 2.8 Tree row (file explorer, tags, outline)

[css `.tree-item-self`, `.tree-item-children`, `.tree-item-flair`; js for the indent]

| Property | Value |
|---|---|
| Height | 24.9px, plus a 2px gap below |
| Padding | 4px 8px 4px 24px (the 24px holds the chevron) |
| Radius | 8px |
| Text | 13px/400, line height 1.3, ellipsis |
| Indent per level | 17px (12 margin + 4 padding + 1 guide) |
| Indent guide | 1px, `rgba(0,0,0,0.12)` / `rgba(255,255,255,0.12)` |
| Chevron | 10px glyph, **4px stroke**, in a 16px box; `#ababab` / `#666666`, both states; rotates -90° when collapsed |
| Count (`.tree-item-flair`) | 12px, `#ababab` / `#666666`, no background, right-aligned; `#5c5c5c` / `#b3b3b3` on row hover |
| Container padding | 4px 12px 24px (`.nav-files-container`) |

| State | Background | Text |
|---|---|---|
| Rest | none | `#5c5c5c` / `#b3b3b3` |
| Hover | `rgba(0,0,0,0.067)` / `rgba(255,255,255,0.067)` | `#222222` / `#dadada` |
| `.is-active` (open) | `rgba(0,0,0,0.067)` / `rgba(255,255,255,0.067)` | `#222222` / `#dadada` |
| `.is-selected` (multi-select) | `rgba(138,92,245,0.15)` | `#222222` / `#dadada` |
| `.is-active` tag in the tag pane | `#9873f7` / `#8a5cf5` | `#ffffff`; count `#222222` / `#dadada` on hover fill |
| Drop target | `--interactive-accent` at 10% | `#8a5cf5` / `#a68af9` |
| Being dragged | `#9873f7` / `#8a5cf5` | `#ffffff` |
| Keyboard focus | `0 0 0 2px` `#bdbdbd` / `#555555` | |
| Renaming | same ring; `0 0 0 2px` `#9873f7` / `#8a5cf5` while the text is focused | `#222222` / `#dadada` |
| Cut | opacity .5 | |

- **The solid tag-pane row is in the CSS, but I did not find the script that turns it on.** Clicking a tag opens a search instead [js], so Obsidian has no persistent tag filter to copy behaviour from.
- **The active row looks exactly like a hovered row**, and its weight does not change (`--nav-item-weight-active: inherit`).
- Rename is **inline contenteditable** in the row, not a separate input box.
- Counts belong to the tag pane and outline-style views. The file explorer shows an extension label instead (`.nav-file-tag`: 9px/600, uppercase, `#ababab` / `#666666`); I found no folder counts in it.
- I found no hover-revealed tools on file explorer or tag rows. Actions live in the context menu.

### 2.9 Tabs

[css `.workspace-tab-header*`]

| | Main tab | Sidebar tab (icon only) |
|---|---|---|
| Bar | 40px, `#f6f6f6` / `#282828`, 1px bottom border `#e4e4e4` / `#333333` | same |
| Tab | 200px default, 320px max | 28 × 25px |
| Active | `#ffffff` / `#1c1c1c`, radius 10px 10px 0 0, 1px outline `#e4e4e4` / `#333333`, flared 10px bottom curves, merges into the page | hover fill, radius 8px |
| Hover | inner fill `--background-modifier-hover`, radius 8px | same |
| Text | 13px; `#5c5c5c` / `#b3b3b3`, current `#222222` / `#dadada` | icon `#5c5c5c` / `#b3b3b3`, active `#222222` / `#dadada` |

Unfocused window: inactive tab text drops to `#ababab` / `#666666`.

### 2.10 Tooltip

[css `.tooltip`] Padding 8px 12px (32.9px high), radius 12px, 13px/400, max width 300px, centred, 5px arrow. Background `rgba(0,0,0,0.9)`, text `#fafafa`, `--shadow-s`. Dark in **both** modes. `.mod-error`: 200px wide, solid `#e93147` / `#fb464c`.

### 2.11 Menu

[css `.menu`, `.menu-item`] (native by default on macOS; see above)

- **Panel:** `#f6f6f6` / `#282828`, 1px border `#dadada` / `#3f3f3f`, radius 8px, 6px padding, `--shadow-s`.
- **Item:** 24.9px high, padding 4px 8px, gap 8px, radius 4px, 13px. Selected: `rgba(0,0,0,0.067)` / `rgba(255,255,255,0.067)`, text unchanged. Icon 16px `#5c5c5c` / `#b3b3b3`. Warning `#e93147` / `#fb464c`. Disabled `#ababab` / `#666666`.
- **Separator:** 1px `#e4e4e4` / `#333333`, 6px vertical margin, full bleed.

### 2.12 Modal

[css `.modal`, `.modal-bg`, `.modal-container.mod-dim .modal`; js for scrim opacity]

- **Dialog:** 560px wide, max 80vw × 85vh, min height 100px, padding 16px, radius **24px** (12px off macOS), `#ffffff` / `#1c1c1c`, 1px border `#dadada` / `#3f3f3f`, `--shadow-l`.
- **Scrim:** `rgba(220,220,220,0.4)` / `rgba(10,10,10,0.4)` at a further .85 opacity, so effectively **.34** alpha. In light mode it is a pale grey, not black.
- **Title:** 15px/600, line height 1.3, start-aligned, 11.25px (.75em) below it. **Body:** 15px.
- **Buttons:** right-aligned, 8px gap, 22.5px (1.5em) above.
- **Close ×:** absolute, 6px from the top and end corner, 4px padding.
- Large modals (settings): 90vw × 85vh, max 1100 × 1000px.

### 2.13 Prompt and suggestions

[css `.prompt`, `input.prompt-input`, `.suggestion-item`]

- **Prompt:** 700px, max 80vw × 70vh, radius 12px, 1px border `#dadada` / `#3f3f3f`, `#ffffff` / `#1c1c1c`, `--shadow-l`.
- **Input:** 49px high measured, 24px padding, 15px, borderless except a 1px bottom rule in `#f6f6f6` / `#282828`.
- **Results:** 12px padding. **Item:** 31.5px high, padding 6px 12px, radius 4px, 15px. Selected: `rgba(0,0,0,0.067)` / `rgba(255,255,255,0.067)`. Match highlight: weight 700, no colour.
- **Hint row:** 12px, `#5c5c5c` / `#b3b3b3`, centred.
- **Autocomplete popover** (used by the property editor): max 500 × 300px, `#ffffff` / `#1c1c1c`, radius 8px, 1px border `#e4e4e4` / `#333333`, `--shadow-s`, 6px padding; property items 13px, 6px 8px.

### 2.14 Notice

[css `.notice`, `.notice-container`; js] Fixed top right (container 22px from the top, 10px padding), max width 300px, padding 8px 12px (32.9px for one line), radius 8px, 13px/400, line height 1.3, 14px between notices. Background `rgba(0,0,0,0.9)`, text `#fafafa`, no border, **no shadow**. Dark in both modes.

Hides after 4000ms by default, pauses on hover, then hides 1000ms after the pointer leaves; a click dismisses it. There is **no error variant** in the CSS.

### 2.15 Tables

**Bases table** (the database view; the closest thing to our book table) [css `.bases-*`]

| Part | Value |
|---|---|
| Toolbar | 40px high, 1px bottom border `#e4e4e4` / `#333333`; `.text-icon-button` controls; result count 12px `#5c5c5c` / `#b3b3b3` |
| Row height | 30px, fixed |
| Header row | 30px, sticky, `#ffffff` / `#1c1c1c`; text .875em (13.125px in a pane [measured]) / 400 in `#5c5c5c` / `#b3b3b3`; no `text-transform`; 14px property-type icon |
| Header hover | `rgba(0,0,0,0.067)` / `rgba(255,255,255,0.067)` |
| Sort arrow | 14px icon at the end, `#5c5c5c` / `#b3b3b3`; the label fades out under it (24px mask) |
| Cell | padding 4px 8px, .875em, nowrap with ellipsis; numbers right-aligned with tabular figures; checkboxes centred |
| Lines | 1px `#e4e4e4` / `#333333` between rows **and** columns, drawn with `box-shadow` |
| Row hover | `transparent` (**none**) |
| Active cell | `0 0 0 2px` `#bdbdbd` / `#555555`, radius 2px |
| Editing cell | `0 0 0 2px` `#9873f7` / `#8a5cf5` |
| Selected cell range | `rgba(138,92,245,0.1)`, blended `darken` / `lighten` |
| Read-only cell | `#fafafa` / `#232323` |
| Group heading | 30px row on `#fafafa` / `#232323` |
| Footer summary | sticky; 13px `#5c5c5c` / `#b3b3b3` |

Selection is by cell, not by row, and there are no row checkboxes.

**Markdown table** [css `.markdown-rendered th, td`]: padding 4px 8px, 1px borders all round `#e4e4e4` / `#333333`, 16px text, header 600, line height 1.3, top-aligned, no zebra, no hover.

### 2.16 Callout

[css `.callout`] Padding 12px 12px 12px 24px, radius 4px, no visible border, background = type colour at 10%, title 600 **in the type colour**, like its icon (4px gap); body in `--text-normal`, blend mode `darken` / `lighten`.

Types: warning and question `#ec7500` / `#e9973f`; error, fail, bug `#e93147` / `#fb464c`; info, todo, default `#086ddd` / `#027aff`; success `#08b94e` / `#44cf6e`; tip, important, summary `#00bfbc` / `#53dfdd`; example `#7852ee` / `#a882ff`; quote `#9e9e9e`.

### 2.17 Scrollbar

On macOS Obsidian uses the **native** scrollbar: the `styled-scrollbars` class is added only when `!isMacOS` [js], and `scrollbar-color` is set to `#808080` on transparent [css `body:not(.styled-scrollbars)`]. Elsewhere: 12px track, 12px radius, thumb at 10% mono, hover 20%.

### 2.18 View header and status bar

- **View header** [css `.view-header`]: 40px (from the rule, not measured), padding 0 12px, gap 8px, `#ffffff` / `#1c1c1c`, bottom border **transparent**. Title 13px/400: `#5c5c5c` / `#b3b3b3`, or `#222222` / `#dadada` in the active pane. Breadcrumb parents `#5c5c5c` / `#b3b3b3`, separators `#ababab` / `#666666`.
- **Status bar** [css `.status-bar`]: a small tab fixed to the **bottom right**, not a full-width strip. 27px high, padding 4px, `#f6f6f6` / `#282828`, 1px top and left border `#e4e4e4` / `#333333`, radius 8px 0 0 0, 12px `#5c5c5c` / `#b3b3b3`, tabular figures.

### 2.19 Focus ring

One colour everywhere: `--background-modifier-border-focus`, `#bdbdbd` / `#555555`.

| Width | Used by |
|---|---|
| 3px, `:focus-visible` | Buttons, dropdowns, `.clickable-icon`, pill buttons |
| 2px, `:focus-visible` | Checkboxes, `.text-icon-button`, settings nav, toggles (as an outline) |
| 2px, `:focus` | Text inputs |
| 2px **accent** | Only while editing text in place: tree rename, Bases cell |

No offset gap. `:focus { outline: none }` is global, and links have no ring of their own.

### 2.20 Empty state

- **Full view** [css `.empty-state`]: centred, max height 280px, balanced text. Title at h2 size (21.93px [measured]) / 680. Actions stack 8px apart as 13px borderless pill buttons.
- **Panel** [css `.pane-empty`]: 13px `#ababab` / `#666666`, centred, padding 24px 16px.

---

## 3. Layout and surfaces

### 3.1 Regions

| Region | Size | Surface | Source |
|---|---|---|---|
| Ribbon | 44px, padding 8px 4px 12px, 4px gap | `#f6f6f6` / `#282828`; `#ffffff` / `#1c1c1c` when the sidebar is closed; 1px end border | [css `.workspace-ribbon`] |
| Left and right sidebars | 300px default, 200px min, up to 80% of the window; collapse when dragged below 50px | `#f6f6f6` / `#282828` | [js `size=300`, `u4=200`], [css `.workspace-tabs .workspace-leaf`] |
| Tab bar | 40px | `#f6f6f6` / `#282828` | [css] |
| Main pane | flexible | `#ffffff` / `#1c1c1c` | [css `.workspace-split.mod-root`] |
| Divider | 1px `#e4e4e4` / `#333333`; 3px `#9873f7` / `#8a5cf5` on hover | starts below the 40px header | [css `.workspace-leaf-resize-handle`] |
| Reading column | 700px max, 32px margins | | [css `--file-line-width`, `--file-margins`] |

Sidebar panes have no view header.

### 3.2 How surfaces stack

| Level | Light | Dark |
|---|---|---|
| Content | `#ffffff`, the **lightest** | `#1c1c1c`, the **darkest** |
| Inset or grouped (`-primary-alt`) | `#fafafa` | `#232323` |
| Chrome (`-secondary`) | `#f6f6f6` | `#282828` |
| Form field | `#ffffff` | `#2e2e2e` |
| Control, hairline | `#e4e4e4` | `#333333` |
| Floating border | `#dadada` | `#3f3f3f` |

- **Light:** the page is bright and the chrome recedes. **Dark:** the page is a well and the chrome is raised. The page is the extreme value in both.
- Neighbouring surfaces differ by only 9-12 levels out of 255. Hairlines do the separating, not contrast or shadow.
- **Dialogs and prompts use the page colour** and lift with a border and shadow. **Menus use the sidebar colour.**
- Inputs are white boxes in light mode but *raised* grey fills in dark mode.

### 3.3 Properties panel (sidebar)

The closest match for our inspector. [css `.metadata-*`, `.workspace>.workspace-split:not(.mod-root) .metadata-container`]

- **Rows:** 28px content height, 0 gap, 1px divider `#e4e4e4` / `#333333`, no radius, no hover ring.
- **Label:** 135px wide in the sidebar (9em), 13px/400, `#5c5c5c` / `#b3b3b3`, 14px type icon.
- **Value:** 13px, `#222222` / `#dadada`, padding 4px 8px, **no visible box at rest**. While focused: `rgba(0,0,0,0.067)` / `rgba(255,255,255,0.067)` plus a 2px grey ring on the row.
- **In a document** instead: 3px gap, 6px radius, no divider, 14px text, 1px `#dadada` / `#3f3f3f` ring on hover.
- "Add property" is a quiet text button below, 6px start padding, .5em above.

### 3.4 PDF viewer

Obsidian embeds PDF.js, as we do. [css `.pdf-*`; js for toolbar contents and order]

**Toolbar:** 39px (30px controls + 4px padding + 1px border), padding 4px 12px, `#ffffff` / `#1c1c1c`, 1px bottom border `#e4e4e4` / `#333333`, 4px gap. Everything is left-aligned; the right group is filled only for PDFs embedded in notes. There are no previous/next page buttons.

Order: sidebar toggle · sidebar options ▾ · *12px spacer* · zoom out · *divider* · zoom in · display options ▾ · *12px spacer* · page input · "of N".

- **Buttons:** `.clickable-icon`, 28 × 24px, no labels.
- **Divider:** 1 × 16px `#e4e4e4` / `#333333`.
- **Page input:** 57px wide (`7ch`), 30px high, right-aligned, tabular figures. **Page count:** 13px `#222222` / `#dadada`, tabular.
- **There is no zoom percentage.** Fit width, fit height, page spread and "Adapt to theme" are in the display options menu.

**Sidebar:** 140px, `#ffffff` / `#1c1c1c` (the **page** colour, not the chrome colour), 1px end border, slides in over 275ms; the page area shifts with it. Shows thumbnails **or** outline.

- **Outline rows** are standard tree rows. Without children, start padding is 24px. The current section gets `.mod-active`: `rgba(0,0,0,0.067)` / `rgba(255,255,255,0.067)`.
- **Thumbnails:** 12px panel padding, 8px transparent border that takes the hover fill when hovered or selected; page number badge 12px on `#f6f6f6` / `#282828`.

**Canvas:** background `#ffffff` / `#1c1c1c`, so it is the same as the page surface, with no darker desk behind. Pages are separated by a transparent border of 4px × zoom, and by the page shadow:

| Variable | Light | Dark | Defined as |
|---|---|---|---|
| `--pdf-background` | `#ffffff` | `#1c1c1c` | `var(--background-primary)` |
| `--pdf-shadow` | `0 0 0 1px rgba(0,0,0,0.05), 0 2px 8px rgba(0,0,0,0.1)` | `0 0 0 1px #333333` | `0 0 0 1px rgba(0, 0, 0, .05), 0 2px 8px rgba(0, 0, 0, .1)` / `0 0 0 1px var(--background-modifier-border)` |
| `--pdf-thumbnail-shadow` | `0 0 0 1px rgba(0,0,0,0.15), 0 2px 8px rgba(0,0,0,0.2)` | `0 0 0 1px #333333` | `0 0 0 1px rgba(0, 0, 0, .15), 0 2px 8px rgba(0, 0, 0, .2)` / `0 0 0 1px var(--background-modifier-border)` |

**Dark mode:** pages stay **white** unless the user picks "Adapt to theme"; it is off until chosen (`pdfjs-is-themed` in local storage [js]). When on, pages render on `--pdf-page-background`.

**Find highlights:** match `#e0ac00` / `#e0de71`, current `#8a5cf5`, each with a 2px spread, inside a text layer at .2 opacity.

### 3.5 Floating panel

The nearest match is graph view's settings panel, which floats over the canvas. [css `.graph-controls`] 240px wide, 12px from the top and end edges, `#f6f6f6` / `#282828`, 1px border `#dadada` / `#3f3f3f`, radius 8px, `--shadow-s`, scrolls inside. Sections: padding 6px 12px, 1px divider, collapsible 13px/500 headers. Close button 8px from the end, 6px from the top. Collapsed, it shrinks to one icon button.

---

## 4. Principles the values show

1. **Neutral chrome, one accent.** Every base colour has equal R, G and B. Colour comes from one HSL triple and appears only on primary buttons, checked controls, links and tags. An open file is grey, not purple.
2. **State is a wash, not a new colour.** Hover, open row, selected menu item, pressed icon and active sidebar tab all use the same 6.7% black or white overlay, so it works on any surface.
3. **Hierarchy by text tone, not weight.** Rows, tabs, buttons and table headers are all 13px/400. Emphasis is the step `text-faint` → `text-muted` → `text-normal`. A selected row gets darker, never bolder.
4. **Flat until it floats.** No shadows on the workspace, buttons or inputs (macOS). Shadows appear on menus, popovers, tooltips and dialogs only.
5. **The page is the extreme.** `--background-primary` is the lightest surface in light mode and the darkest in dark; chrome sits one small step away.
6. **Dense and regular.** A 4px grid, 30px controls, 25px rows, 40px bars, 30px table rows.
7. **Instant response.** Buttons, rows, menus and dialogs have no transition. Motion is kept for things that travel: the chevron, the toggle, a sliding panel.
8. **Rounder as it gets more separate.** 4px for items inside things, 8px for controls and rows, 12px for tooltips and prompts, 24px for macOS dialogs, full pills for tags and search.

---

## 5. Contrast (WCAG)

WCAG 2.x ratios, computed by script; `a + b` means b is composited over a. **Text needs 4.5:1; borders, controls and focus rings need 3:1.**

| Foreground | Background | Light | Dark |
|---|---|---|---|
| `--text-normal` | `--background-primary` | 15.91 | 12.19 |
| `--text-normal` | `--background-secondary` | 14.72 | 10.55 |
| `--text-muted` | `--background-primary` | 6.69 | 8.13 |
| `--text-muted` | `--background-secondary` | 6.19 | 7.03 |
| `--text-faint` | `--background-primary` | **2.30** fails | **2.97** fails |
| `--text-faint` | `--background-secondary` | **2.12** fails | **2.57** fails |
| `--text-accent` | `--background-primary` | **4.26** fails | 6.19 |
| `--text-accent` | `--background-secondary` | **3.94** fails | 5.35 |
| `--text-error` | `--background-primary` | **4.20** fails | 4.94 |
| `--text-error` | `--background-secondary` | **3.89** fails | **4.27** fails |
| `--text-warning` | `--background-primary` | **2.95** fails | 7.27 |
| `--text-warning` | `--background-secondary` | **2.73** fails | 6.29 |
| `--text-success` | `--background-primary` | **2.61** fails | 8.44 |
| `--text-success` | `--background-secondary` | **2.41** fails | 7.30 |
| `--text-normal` | `--background-secondary` + `--background-modifier-hover` | 12.69 | 8.59 |
| `--text-muted` | `--background-secondary` + `--background-modifier-hover` | 5.33 | 5.73 |
| `--text-faint` | `--background-secondary` + `--background-modifier-hover` | **1.83** fails | **2.09** fails |
| `--text-normal` | `--background-secondary` + `--nav-item-background-selected` | 12.30 | 8.99 |
| `--text-normal` | `--background-primary` + `--table-selection` | 14.06 | 11.00 |
| `--tag-color` | `--background-primary` + `--tag-background` | **3.83** fails | 5.58 |
| `--tag-color` | `--background-secondary` + `--tag-background` | **3.56** fails | 4.83 |
| `--text-normal` | `--interactive-normal` | 12.51 | 9.04 |
| `--text-on-accent` | `--interactive-accent` | **3.43** fails | **4.26** fails |
| `--text-on-accent` | `--interactive-accent-hover` | **2.75** fails | **2.75** fails |
| `--text-on-accent` | `--background-modifier-error` | **4.20** fails | **3.45** fails |
| `--checkbox-marker-color` | `--checkbox-color` | 3.43 | 4.00 |
| `--input-placeholder-color` | `--background-modifier-form-field` | **2.30** fails | **2.37** fails |
| `--checkbox-border-color` | `--background-primary` | **2.30** fails | **2.97** fails |
| `--background-modifier-border` | `--background-primary` | **1.27** fails | **1.35** fails |
| `--background-modifier-border-focus` | `--background-primary` | **1.88** fails | **2.29** fails |
| `--background-modifier-border-focus` | `--background-secondary` | **1.74** fails | **1.98** fails |
| `--interactive-accent` | `--background-primary` | 3.43 | 4.00 |
| `--interactive-accent` | `--background-secondary` | 3.17 | 3.46 |
| `--nav-collapse-icon-color` | `--background-secondary` | **2.12** fails | **2.57** fails |
| `--notice-color` | `--background-primary` + `--notice-background` | 16.76 | 19.78 |

**Do not copy these unchanged:**

- **White on the accent button** (3.43 light, 4.26 dark), and on its hover (2.75 in both), at 13px/400.
- **White on the solid red button** (4.20 light, 3.45 dark).
- **`--text-faint`** is 2.1-3.0 everywhere. Obsidian uses it for counts, placeholders and empty-state text. Use `--text-muted` for anything that must be read, such as our book counts.
- **The grey focus ring** is 1.7-2.3, below 3:1. Our accent ring is the safer choice.
- **Accent text and tags** in light mode: 3.6-4.3.
- **Error text:** 3.9-4.2 in light mode, and 4.27 on dark sidebars.
- **Checkbox outline:** 2.3 / 2.97.

The 1.3 hairline borders are decorative between surfaces, so WCAG does not require 3:1 there. They matter only where a border is the sole sign of a control, such as a text input.

---

## 6. Docs and shipped CSS disagree

Shipped CSS wins. Checked for the Foundations pages and the component pages used here, not every docs page.

| Variable | [docs] | Shipped 1.15.1 |
|---|---|---|
| `--radius-xl` | 16px | **24px** |
| `--icon-m` | 18px | **16px** |
| `--icon-m-stroke-width` | 1.75px | **2px** |
| `--size-4-10` | not listed | **40px** |
| `--bases-table-text-size` | listed | does not exist; it is **`--bases-table-font-size`** |
| `--nav-heading-color-colapsed-hover` | misspelt | **`--nav-heading-color-collapsed-hover`** |
| `.mod-macos` overrides | not mentioned on the Foundations pages | see [§1.8](#18-what-macos-overrides) |

The docs mark the `*-rgb` and `*-hsl` variables as deprecated since 1.13, in favour of `color-mix()` in OKLCH. Use `color-mix()`.

---

## 7. What maps to ttrpg-shelf

| Our part | Obsidian equivalent | Tokens and values | Fit |
|---|---|---|---|
| Page, sidebar, inspector surfaces | Main pane; sidebars | Page `--background-primary`; both side panels `--background-secondary`. **Reverses ours in light mode**, where our side panels are the lighter surface; dark already goes the same way. | Direct |
| Collection tree row | `.tree-item-self` | 25px, 13px, padding 4/8/4/24, radius 8, 17px indent with guides (ours: 26px, 14px, no guides) | Direct |
| Current collection | `.is-active` | `--nav-item-background-active`, `--text-normal`, weight 400 (ours: accent tint, 600) | Direct |
| Collection and tag counts | `.tree-item-flair` in the tag pane | 12px, right-aligned. Use `--text-muted`, not `--text-faint` | Direct, but change the colour |
| Hover tools (+ ✎ ×) | **None.** Obsidian uses a context menu | Build from `.clickable-icon` with `--icon-xs`, `--background-modifier-hover` | **Gap** |
| Inline rename | `.is-being-renamed` | Edit in the row; 2px `--interactive-accent` ring | Direct |
| "Collections" and "Tags" headings | `--nav-heading-*` | Weight 500, `--text-normal`, sentence case (ours: 11px uppercase). 13px is [inferred] from the row size | Close |
| Tag filter, on | `.tag-pane-tag.is-active` | Solid `--interactive-accent`, `--text-on-accent`. For several tags at once, `--nav-item-background-selected` is quieter and passes contrast | Styling only; Obsidian has no persistent tag filter |
| All / Any toggle | **No segmented control.** Obsidian uses a dropdown (`.conjunction.dropdown`) or a toggle | Suggest: track `--background-modifier-border`, selected `--background-primary`, 13px, radius 8 outer / 4-6 inner. This is our design, not Obsidian's | **Gap** |
| Book table | Bases table | 30px rows, 13.125px, sentence-case muted headers at 400, 1px row and column lines, no outer radius | Direct |
| Row hover | **None** in Bases | Use `--background-modifier-hover` | **Gap**, easy |
| Row checkbox | `input[type=checkbox]` | 16px, radius 4, `--checkbox-*`. Bases has no selection column | Component yes, pattern no |
| Selected row | **None** (cells only). Nearest: `.tree-item-self.is-selected` or `--table-selection` | Accent at 15% or 10% | **Gap**, borrowed |
| Missing book row | **None.** Nearest: unresolved link (`--link-unresolved-opacity` .7), cut file (.5) | Suggest `--text-muted` plus a `.flair` label; avoid opacity | **Gap** |
| Missing-file message | `.callout` warning, or `.metadata-error-container` | Orange or red at 10%, radius 4. The orange title is only 2.66 / 6.16 on its tint, so use `--text-normal` for the title | Direct, but fix the contrast |
| Tags in table rows | `a.tag`, or the tags-property pill | `--tag-background`, `--tag-color`, pill radius | Direct |
| Inspector panel | Sidebar properties | 13px, 28px rows, 1px dividers, labels `--text-muted` | Direct |
| Tag chips with × | Tags-property pill | Accent tint, always-visible 14px × | Direct |
| Collection chips with × | Base `.multi-select-pill` | 1px border, muted text | Direct |
| Partly applied chip (2/5) | **None** | Keep our dashed border, with `--pill-border-color-hover` | **Gap** |
| Add a tag | `.multi-select-input` + suggestion popover | Borderless input inside the pill area; 13px suggestions | Better than our `<datalist>` |
| Title search | `.search-input-container` | 30px, full pill on macOS, 16px icon | Direct |
| Sort select | Quiet `.dropdown`, or a Bases toolbar button | Transparent, `--text-muted`, 24-25px | Direct |
| Result count | `.bases-toolbar-result-count` | 12px `--text-muted` | Direct |
| Primary button | `.mod-cta` | `--interactive-accent`; darken it for contrast | Direct, but fix the contrast |
| Default button | `button` | `--interactive-normal`, no border. Add our own hover | Direct, but add a hover |
| Danger button ("Forget…") | `.mod-destructive` for the button; `.mod-warning` to confirm | Red text on red 10%; solid red. White on the solid red fails AA (4.20 / 3.45) | Direct, but fix the contrast |
| Dice panel | `.graph-controls` | 240px (ours 300), radius 8, `--menu-background`, `--shadow-s` | Close |
| Dice total (40px) | **None.** The largest UI token is 20px | Our own size; use 600 and tabular figures | **Gap** |
| Reader toolbar | `.pdf-toolbar` | 39px, `--background-primary`, icon buttons | Direct |
| Pager | `.pdf-page-input` + `.pdf-page-numbers` | 7ch, 30px, right-aligned | Direct |
| Zoom − % + | Zoom out, divider, zoom in | **No percentage shown**; ours would be 13px tabular `--text-muted` | Partial gap |
| Fit width | Item in the display options menu | Icon button with a chevron | Direct, but moves into a menu |
| Book title in the reader | **Not in the PDF toolbar**; it is in the view header above | 13px, left-aligned, `--text-normal` | Partial gap |
| Outline panel | PDF sidebar, outline view | Tree rows; current section highlighted; `--background-primary`; 140px default (ours 260) | Direct |
| Reader canvas | `.pdf-container` | `--pdf-background` + `--pdf-shadow` (ours: a darker desk) | Direct |
| Empty shelf | `.empty-state` | 22px/680 title, 13px actions | Direct |
| "No books match" | `.pane-empty` | 13px; use `--text-muted` | Direct, but change the colour |
| Scan report, errors | `.notice` toast | Near-black, top right, 4s | Direct for reports. **No error variant**; keep errors inline |
| Serif titles | **None** | System font only | Our choice: keeping the serif is a deliberate departure |

---

## 8. Not verified

- **The live app was not inspected.** Sizes marked [measured] come from Obsidian's real CSS over a reconstructed DOM in Chrome, with San Francisco as the system font. Text-dependent widths may differ slightly.
- **Bases cell text size:** `.875em` of a 15px pane = 13.125px. Editable cells use a different element and were not confirmed.
- **Hover, focus and pressed states** were read from rules, not triggered.
- **WebKit rendering** (what Tauri uses) was not tested, including `corner-shape`, `color-mix(in oklch, …)` and `scrollbar-color`.
- **Fine-grained heading weights** depend on the installed font being variable.
