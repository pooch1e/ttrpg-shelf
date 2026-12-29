# Notion design system: resolved reference

Research input for the ttrpg-shelf redesign. It feeds a side-by-side page that re-renders this app in Notion's tokens, so exact values come first.

- **Web build read:** `data-notion-version="23.13.20261224.2014"`, from the logged-out page `https://app.notion.com/login` (`www.notion.so/login` redirects there) and its public files under `https://app.notion.com/_assets/`.
- **Desktop build read:** Notion.app **7.44.1**, `.webpack/renderer/tabs/index.js` inside `app.asar`. The Mac app is a shell around the web app, so the web files are the source for nearly everything here.
- **Date read:** 2026-12-29. Files were read as text and never run. No account, cookie, cache or user data was read.

## How to read this

| Tag | Meaning |
|---|---|
| SHIPPED | Literal value in Notion's shipped CSS or JS. |
| FIRST-PARTY | Stated by Notion in its help centre, blog, release notes or developer docs. |
| INFERRED | Worked out from shipped code (a formula, or which token applies), not a literal. |
| SECONDARY | Third-party source. **None is used in this file.** |

**Source keys.** File names are relative to `https://app.notion.com/_assets/`. "Module" numbers are webpack module ids; search the file for `NNNNNN(`.

| Key | File |
|---|---|
| [T] | `9907-f0cd3b8de9a90ae4.css`: every colour and shadow variable. Light is `:root,.notion-light-theme`; dark is `.notion-dark-theme` inside `@media screen`. |
| [C] | `main-12016f39f18dccb5.css`: atomic component classes and global rules. |
| [M] | `22037-6c624d8773aacfda.js` module 831177: maps theme paths to CSS variables. Its 755 variables are identical to the set in the desktop bundle. |
| [B] | `99676-78a4614e7cdd70d7.js`: buttons, font stacks, colour-state formula. |
| [F] | `ClientFramework-d4761f75049a15de.js`: type scale (module 649316), animation. |
| [P] | `UISpacePermissionGroupToken-fc0a6dea9eed0ce1.js`: shared UI components. |
| [V] | `CollectionViewBlock-266af0b4b7a222de.js` module 144492: databases. |
| [S] | `mainApp-ffeded90dff90a4f.js`, `13074-d76d174afdf7345e.js`, `SidebarContentContainerSimplification-d4c695046975f1aa.js`: sidebar. |
| [K] | `peekRenderer-fb145ed89b317654.js`: peek panel. |

**Conventions**

- `a / b` means light / dark. One value applies to both. Eight-digit hex includes alpha (`#rrggbbaa`).
- Sizes are the desktop branch of the code; phone sizes are left out.
- Default contrast. Notion also has a separate high contrast mode (FIRST-PARTY, [account settings](https://www.notion.com/help/account-settings)); its values were not captured.
- **Nothing was measured in a running, logged-in app.** Component values are read from style code. Notion ships experiments, so some users may see a different branch.

### Things that will trip you up

1. **Colour lists found online are out of date.** Text is no longer `#37352f`; `text.primary` is `#2c2c2b` / `#f0efed`. The old `rgba(55,53,47,…)` values still ship, but only in older tokens such as `state.hover`.
2. **There are two blues.** `#2783de` fills buttons, checkboxes and toggles. `#2383e2` draws focus rings and selection. They are close enough to mix up.
3. **Dark mode does not swap the accent.** `#2783de` and the danger red `#e56458` are the same in both modes, and so is coloured text (`{c}.text.secondary` has no dark override in [T]). Tag text and tag fills do change.
4. **Dark elevation is lightness plus a 1px ring**, not a bigger shadow. Page `#191919`, sidebar and panels `#202020`, popovers `#252525`.
5. **Tooltips stay dark in both modes**, and so do toasts.
6. **"Green" is stored as `teal` in block and tag data** but resolves to the `green.*` tokens. The separate `teal.*` tokens are not in the user palette.
7. **`white` flips to black in dark mode** in the theme object. Button text uses a separate constant that is always white.

---

## 1. Colour

Source for every table in this section: values [T], names [M]. "On page" is the alpha colour composited on the page background.

### 1.1 Text and icons

| Theme path | CSS variable | Light | Dark | Use | Tag |
|---|---|---|---|---|---|
| `text.primary` | `--c-texPri` | `#2c2c2b` | `#f0efed` | Body, titles, menu items | SHIPPED |
| `text.secondary` | `--c-texSec` | `#7d7a75` | `#ada9a3` | Labels, table headers, property names | SHIPPED |
| `text.tertiary` | `--c-texTer` | `#a19e99` | `#7d7a75` | Section headings, placeholders, helper text | SHIPPED |
| `text.disabled` | `--c-texDis` | `#bcbab6` | `#5f5e59` | Disabled | SHIPPED |
| `text.accentPrimary` | `--c-texAccPri` | `#5f5e59` | `#bcbab6` | Sidebar rows at rest | SHIPPED |
| `text.inversePrimary` | `--c-texInvPri` | `#f0efed` | `#f0efed` | Text on dark or accent fills | SHIPPED |
| `text.inverseSecondary` | `--c-texInvSec` | `#ada9a3` | `#ada9a3` | Second line in tooltips | SHIPPED |
| `icon.primary` | `--c-icoPri` | `#383836` | `#e6e5e3` | Strong icons | SHIPPED |
| `icon.secondary` | `--c-icoSec` | `#8e8b86` | `#ada9a3` | Default icon buttons | SHIPPED |
| `icon.tertiary` | `--c-icoTer` | `#ada9a3` | `#7d7a75` | Quiet icons, chevrons | SHIPPED |

`text.accentPrimary` is a mid-grey, not the blue accent. In the coloured families it is the strong colour.

### 1.2 Surfaces

| Theme path | CSS variable | Light | Dark | On page: light / dark | Use | Tag |
|---|---|---|---|---|---|---|
| `background.primary` | `--c-bacPri` | `#ffffff` | `#191919` | opaque / opaque | Page, topbar, table | SHIPPED |
| `background.secondary` | `--c-bacSec` | `#f9f8f7` | `#202020` | opaque / opaque | Sidebar | SHIPPED |
| `background.tertiary` | `--c-bacTer` | `#f0efed` | `#383836` | opaque / opaque | Solid neutral fill | SHIPPED |
| `background.elevated` | `--c-bacEle` | `#ffffff` | `#202020` | opaque / opaque | Side peek, dialogs, toasts (dark value) | SHIPPED |
| `popoverBackground` | `--c-popBac` | `#ffffff` | `#252525` | opaque / opaque | Menus and popovers | SHIPPED |
| `popoverWaxPaperBackground` | `--ca-popWaxPapBac` | `#ffffffe6` | `#202020e6` | `#ffffff` / `#1f1f1f` | Translucent popover, with 20px blur | SHIPPED |
| `background.secondaryTranslucent` | `--ca-bacSecTra` | `#42230308` | `#fcfcfc08` | `#f9f8f7` / `#202020` | Input fill | SHIPPED |
| `background.tertiaryTranslucent` | `--ca-bacTerTra` | `#2a1c0012` | `#fffff315` | `#f0efed` / `#2c2c2b` | Default tag, neutral badge | SHIPPED |
| `codeBlockBackground` | `--cd-codBloBac` | `#f7f6f3` | `#ffffff08` | opaque / `#202020` | Code block | SHIPPED |
| `tableHeaderRowColumnBackground` | `--cd-tabHeaRowColBac` | `#f7f6f3` | `#ffffff08` | opaque / `#202020` | Simple-table header cells | SHIPPED |
| `modalUnderlayBackground` | `--ca-modUndBac` | `#0f0f0f99` | `#0f0f0fcc` | `#6f6f6f` / `#111111` | Dialog backdrop | SHIPPED |
| `popupOverlayBackground` | `--ca-popOveBac` | `#0f0f0f99` | `#0f0f0f99` | `#6f6f6f` / `#131313` | Peek and popup overlay | SHIPPED |
| `findHighlightMatch.selectedBackground` | `--ca-finHigMatSelBac` | `#ffcd38e6` | `#ffcd38e6` | `#ffd24c` / `#e8bb35` | Current find match | SHIPPED |
| `findHighlightMatch.unselectedBackground` | `--cl-finHigMatUnsBac` | `#ffcd3866` | `#444137` | `#ffebaf` / opaque | Other find matches | SHIPPED |

### 1.3 Hover, pressed, selected

| Theme path | CSS variable | Light | Dark | On page: light / dark | Use | Tag |
|---|---|---|---|---|---|---|
| `background.interactiveTranslucent` | `--ca-bacIntTra` | `#211b170d` | `#ffffff0e` | `#f4f3f3` / `#262626` | **Current** hover and selected fill: buttons, menu items, sidebar rows, tabs | SHIPPED |
| `background.interactive` | `--c-bacInt` | `#f4f3f3` | `#262626` | opaque / opaque | Same, solid | SHIPPED |
| `state.hover` | `--ca-staHov` | `#37352f0a` | `#ffffff0e` | `#f7f7f7` / `#262626` | Older generic hover | SHIPPED |
| `state.pressed` | `--ca-staPre` | `#37352f1a` | `#ffffff21` | `#ebeaea` / `#373737` | Older generic pressed | SHIPPED |
| `buttonHoveredBackground` | `--ca-butHovBac` | `#37352f0f` | `#ffffff0e` | `#f3f3f3` / `#262626` | Older button hover | SHIPPED |
| `buttonPressedBackground` | `--ca-butPreBac` | `#37352f29` | `#ffffff08` | `#dfdfde` / `#202020` | Older button pressed | SHIPPED |
| `tableRowHoveredBackground` | `--ca-tabRowHovBac` | `#37352f06` | `#ffffff0e` | `#fafafa` / `#262626` | Add-row and similar table hovers | SHIPPED |
| `cardHoveredBackground` | `--cl-carHovBac` | `#37352f0a` | `#2f2f2f` | `#f7f7f7` / opaque | Card hover | SHIPPED |
| `sidebarItemSelectedBackground` | `--ca-sidIteSelBac` | `#00000008` | `#ffffff0e` | `#f7f7f7` / `#262626` | Older sidebar selected row | SHIPPED |
| `whiteButtonBackground` | `--c-whiButBac` | `#ffffff` | `#252525` | opaque / opaque | Dialog outline button | SHIPPED |
| `whiteButtonHoveredBackground` | `--c-whiButHovBac` | `#efefee` | `#2f2f2f` | opaque / opaque | Its hover | SHIPPED |
| `whiteButtonPressedBackground` | `--c-whiButPreBac` | `#dfdfde` | `#252525` | opaque / opaque | Its pressed | SHIPPED |
| `palette.uiBlue.100` | `--ca-palUiBlu100` | `#2383e212` | `#2383e212` | `#eff6fd` / `#1a2027` | Cell-range selection | SHIPPED |
| `palette.uiBlue.200` | `--ca-palUiBlu200` | `#2383e224` | `#2383e224` | `#e0edfb` / `#1a2835` | Selected block or row overlay | SHIPPED |

**State formula** [B module 133251], SHIPPED as code; the results below are INFERRED because the browser computes them.

- Translucent token: `alpha * (1 + 0.5 * factor)`. Hover uses factor 1, pressed uses 2.
- Opaque token: HSL lightness shifted by 5 points on hover and 10 on pressed.
- Quiet buttons set `useColorAsHovered`, so hover is the token itself and only pressed is adjusted.

| Result | Light | Dark | Tag |
|---|---|---|---|
| Plain button or tab, pressed (alpha x2) | `#211b171a` | `#ffffff1c` | INFERRED |
| Outline button, pressed (alpha x1.5) | `#211b1714` | `#ffffff15` | INFERRED |
| Selected tab, hovered (alpha x1.5) | `#211b1714` | `#ffffff15` | INFERRED |

### 1.4 Borders

| Theme path | CSS variable | Light | Dark | On page: light / dark | Use | Tag |
|---|---|---|---|---|---|---|
| `border.primary` | `--c-borPri` | `#e6e5e3` | `#383836` | opaque / opaque | Dialog outline button | SHIPPED |
| `border.secondary` | `--c-borSec` | `#f0efed` | `#2c2c2b` | opaque / opaque | Sidebar edge, dividers | SHIPPED |
| `border.strong` | `--c-borStr` | `#d4d3cf` | `#5f5e59` | opaque / opaque | Form fields | SHIPPED |
| `border.primaryTranslucent` | `--ca-borPriTra` | `#1c13011c` | `#ffffeb1a` | `#e6e5e3` / `#30302e` | Input and outline-button borders | SHIPPED |
| `border.secondaryTranslucent` | `--ca-borSecTra` | `#2a1c0012` | `#fffff315` | `#f0efed` / `#2c2c2b` | Table grid lines | SHIPPED |
| `border.strongTranslucent` | `--ca-borStrTra` | `#1b150030` | `#fffceb4e` | `#d4d3cf` / `#5f5e59` | Unchecked checkbox | SHIPPED |
| `tableFrozenSelectedDividerColor` | `--c-tabFroSelDivCol` | `#cad4e1` | `#2f3a48` | opaque / opaque | Frozen column edge while selected | SHIPPED |

### 1.5 Accent, danger, focus

| Theme path | CSS variable | Light | Dark | Use | Tag |
|---|---|---|---|---|---|
| `blue.background.accentPrimary` | `--c-bluBacAccPri` | `#2783de` | `#2783de` | Primary button, checkbox, toggle | SHIPPED |
| `blueButtonHoveredBackground` | `--c-bluButHovBac` | `#0077d4` | `#0077d4` | Primary hover | SHIPPED |
| `blueButtonPressedBackground` | `--c-bluButPreBac` | `#006bc7` | `#006bc7` | Primary pressed | SHIPPED |
| `blue.border.accentPrimary` | `--c-bluBorAccPri` | `#2783de` | `#2783de` | Active cell ring | SHIPPED |
| `blue.text.accentPrimary` | `--c-bluTexAccPri` | `#2783de` | `#2783de` | Active filter text | SHIPPED |
| `blue.text.secondary` | `--c-bluTexSec` | `#387dc9` | `#387dc9` | Blue text | SHIPPED |
| `blue.background.secondaryTranslucent` | `--ca-bluBacSecTra` | `#007cd718` | `#439bff3d` | Active filter fill | SHIPPED |
| `palette.uiBlue.600` | `--c-palUiBlu600` | `#2383e2` | `#2383e2` | Focus ring and selection | SHIPPED |
| `red.background.accentPrimary` | `--c-redBacAccPri` | `#e56458` | `#e56458` | Danger button; also the notification badge | SHIPPED |
| `red.text.accentPrimary` | `--c-redTexAccPri` | `#e56458` | `#e56458` | Danger menu text on hover | SHIPPED |
| `red.text.secondary` | `--c-redTexSec` | `#cf5148` | `#cf5148` | Red text (still below AA, see section 6) | SHIPPED |
| `red.background.secondary` | `--c-redBacSec` | `#fce9e7` | `#502c29` | Error toast fill | SHIPPED |
| `red.border.primary` | `--c-redBorPri` | `#f7d9d5` | `#502c29` | Error toast border | SHIPPED |

Danger hover and pressed use the opaque formula, lightened in both modes [module 245464]: hover `#e8786e`, pressed `#ec8d84`. INFERRED.

| Focus style | Light | Dark | Source | Tag |
|---|---|---|---|---|
| Button, checkbox, tab ring | `0px 0px 0px 2px #f8f8f7, 0px 0px 0px 4px #2383e2, 0px 0px 0px 6px #ffffff40` | `0px 0px 0px 2px #191919, 0px 0px 0px 4px #2383e2, 0px 0px 0px 6px #191919` | [T] `--c-butBluFocRin` | SHIPPED |
| Input focus | `0px 0px 0px 1px #2383e2 inset, 0px 0px 0px 1px #2383e2` | `0px 0px 0px 1px #2383e2 inset, 0px 0px 0px 1px #2383e2` | [T] `--c-inpBluFocRin` | SHIPPED |
| Input error | `0px 0px 0px 1px #cd3c3a inset, 0px 0px 0px 1px #cd3c3a` | `0px 0px 0px 1px #cd3c3a inset, 0px 0px 0px 1px #cd3c3a` | [T] `--c-inpRedFocRin` | SHIPPED |
| Older focus shadow | `#2383e291 0px 0px 0px 1px inset, #2383e259 0px 0px 0px 2px` | `#2383e291 0px 0px 0px 1px inset, #2383e259 0px 0px 0px 2px` | [T] `--c-focSha` | SHIPPED |

### 1.6 Named palette

Official names (FIRST-PARTY): `default`, `gray`, `brown`, `orange`, `yellow`, `green`, `blue`, `purple`, `pink`, `red`. Text and blocks add a `_background` form of each except default ([rich text](https://developers.notion.com/reference/rich-text)). Select, multi-select and status options use the plain names ([property object](https://developers.notion.com/reference/property-object)). Notion's API publishes names only, never hex values.

**Which token each use takes** (SHIPPED): coloured text is `{c}.text.secondary`; a coloured block background is `{c}.background.secondary` [P module 419507]; a tag is `{c}.text.primary` on `{c}.background.tertiaryTranslucent` [B module 632079, function `LD`].

**Coloured text and block backgrounds** (`{c}.text.secondary`, `{c}.background.secondary`)

| Name | Text light | Text dark | Background light | Background dark | Tag |
|---|---|---|---|---|---|
| gray | `#7d7a75` | `#7d7a75` | `#f0efed` | `#383836` | SHIPPED |
| brown | `#9f765a` | `#9f765a` | `#f5ede9` | `#45362d` | SHIPPED |
| orange | `#d27b2d` | `#d27b2d` | `#fbebde` | `#53361f` | SHIPPED |
| yellow | `#cb9434` | `#cb9434` | `#f9f3dc` | `#504425` | SHIPPED |
| green | `#50946e` | `#50946e` | `#e8f1ec` | `#263d30` | SHIPPED |
| blue | `#387dc9` | `#387dc9` | `#e5f2fc` | `#233850` | SHIPPED |
| purple | `#9a6bb4` | `#9a6bb4` | `#f3ebf9` | `#3c2d47` | SHIPPED |
| pink | `#c14c8a` | `#c14c8a` | `#fae9f1` | `#4e2b3c` | SHIPPED |
| red | `#cf5148` | `#cf5148` | `#fce9e7` | `#502c29` | SHIPPED |

**Tag pills** (`{c}.text.primary`, `{c}.background.tertiaryTranslucent`)

| Name | Text light | Text dark | Fill light | Fill dark | Tag |
|---|---|---|---|---|---|
| gray | `#494846` | `#f0efed` | `#1c13011c` | `#fffceb4e` | SHIPPED |
| brown | `#584437` | `#f5ede9` | `#7f330028` | `#ffb8845d` | SHIPPED |
| orange | `#6a4222` | `#fbebde` | `#c4580034` | `#ff8f477b` | SHIPPED |
| yellow | `#655121` | `#f9f3dc` | `#d19c0048` | `#ffbc3575` | SHIPPED |
| green | `#2a533c` | `#e8f1ec` | `#00602628` | `#71ffaf56` | SHIPPED |
| blue | `#264a72` | `#e5f2fc` | `#0076d934` | `#51a6ff7e` | SHIPPED |
| purple | `#553b69` | `#f3ebf9` | `#5c00a324` | `#d093ff6d` | SHIPPED |
| pink | `#68354e` | `#fae9f1` | `#b7004e27` | `#ff85c06d` | SHIPPED |
| red | `#6d3531` | `#fce9e7` | `#ce18002a` | `#ff746986` | SHIPPED |

Default tag: `text.primary` on `background.tertiaryTranslucent` (`#2a1c0012` / `#fffff315`). SHIPPED.

**Tag fills composited**, ready to use as solid colours. INFERRED by script from the table above.

| Name | Light on page | Dark on page | Light on popover | Dark on popover | Tag |
|---|---|---|---|---|---|
| gray | `#e6e5e3` | `#5f5e59` | `#e6e5e3` | `#686762` | INFERRED |
| brown | `#ebdfd7` | `#6d5340` | `#ebdfd7` | `#755b48` | INFERRED |
| orange | `#f3ddcb` | `#88522f` | `#f3ddcb` | `#8e5835` | INFERRED |
| yellow | `#f2e3b7` | `#836426` | `#f2e3b7` | `#896a2c` | INFERRED |
| green | `#d7e6dd` | `#37674c` | `#d7e6dd` | `#3f6f54` | INFERRED |
| blue | `#cbe3f7` | `#355f8b` | `#cbe3f7` | `#3b6591` | INFERRED |
| purple | `#e8dbf2` | `#674d7b` | `#e8dbf2` | `#6e5482` | INFERRED |
| pink | `#f4d8e4` | `#7b4760` | `#f4d8e4` | `#824e67` | INFERRED |
| red | `#f7d9d5` | `#924943` | `#f7d9d5` | `#984f49` | INFERRED |

**Accents, borders and quiet fills** (accent is the same in both modes)

| Name | Accent light | Accent dark | Border light | Border dark | Quiet fill light | Quiet fill dark | Tag |
|---|---|---|---|---|---|---|---|
| gray | `#8e8b86` | `#8e8b86` | `#e6e5e3` | `#383836` | `#2a1c0012` | `#ffffeb1a` | SHIPPED |
| brown | `#b68965` | `#b68965` | `#ebdfd7` | `#45362d` | `#8b2e0016` | `#ffb18131` | SHIPPED |
| orange | `#d5803b` | `#d5803b` | `#f3ddcb` | `#53361f` | `#e0650121` | `#ff934b47` | SHIPPED |
| yellow | `#d8a32f` | `#d8a32f` | `#f2e3b7` | `#504425` | `#d3a80023` | `#ffcd4b3d` | SHIPPED |
| green | `#46a171` | `#46a171` | `#d7e6dd` | `#263d30` | `#00642d17` | `#6cffac28` | SHIPPED |
| blue | `#2783de` | `#2783de` | `#cee3f7` | `#233850` | `#007cd718` | `#439bff3d` | SHIPPED |
| purple | `#b577d6` | `#b577d6` | `#e8dbf2` | `#3c2d47` | `#6600b214` | `#c87dff33` | SHIPPED |
| pink | `#db6999` | `#db6999` | `#f4d8e4` | `#4e2b3c` | `#c5005d16` | `#ff67b13b` | SHIPPED |
| red | `#e56458` | `#e56458` | `#f7d9d5` | `#502c29` | `#df160018` | `#ff685c3d` | SHIPPED |

---

## 2. Typography

### 2.1 Fonts

Notion offers three page styles: Default, Serif and Mono (FIRST-PARTY, [customize your page](https://www.notion.com/help/customize-and-style-your-content)). The app's own interface always uses the sans stack. Source: [B] module 699422.

| Style | Stack | Tag |
|---|---|---|
| Default (sans) and UI | `ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI Variable Display", "Segoe UI", Helvetica, "Apple Color Emoji", "Noto Sans Arabic", "Noto Sans Hebrew", Arial, sans-serif, "Segoe UI Emoji", "Segoe UI Symbol"` | SHIPPED |
| Serif | `Lyon-Text, Georgia, ui-serif, serif` | SHIPPED |
| Mono | `iawriter-mono, Nitti, Menlo, Courier, monospace` | SHIPPED |
| Code | `"SFMono-Regular", Menlo, Consolas, "PT Mono", "Liberation Mono", Courier, monospace` | SHIPPED |

On macOS the sans stack resolves to SF Pro (INFERRED). Lyon-Text and iA Writer Mono are webfonts served by Notion; the licensed files should not be copied, so use the fallbacks.

Weights: light 200, regular 400, medium 500, semibold 600, bold 700. SHIPPED [B module 699422].

### 2.2 Interface scale

Source: [F] module 649316, desktop branch. Most steps also ship `Regular`, `Medium` (500), `Semibold` (600) and `Bold` variants.

| Step | Size / line height | Seen in | Tag |
|---|---|---|---|
| `captionSm` | 10 / 13px | — | SHIPPED |
| `caption2xs` | 11 / 13px | — | SHIPPED |
| `captionXs` | 12 / 16px | — | SHIPPED |
| `caption` | 12 / 16px | Sidebar section headings (500) | SHIPPED |
| `captionMono` | 12 / 20px | — | SHIPPED |
| `bodySm` | 13 / 18px | Small property labels | SHIPPED |
| `body` | 14 / 20px | Default UI text | SHIPPED |
| `bodyLg` | 16 / 24px | — | SHIPPED |
| `titleSm` | 17 / 22px | — | SHIPPED |
| `title` | 20 / 25px | — | SHIPPED |
| `titleLg` | 22 / 26px | — | SHIPPED |
| `titleXl` | 26 / 32px | — | SHIPPED |
| `title2xl` | 30 / 36px | — | SHIPPED |

### 2.3 Page content

Source: [F] module 649316 (`pageContent*`); title cross-checked in `86338-a69cfe2ae218e09b.js` module 770227.

| Style | Size / line height | Weight | Tag |
|---|---|---|---|
| Page title | 40 / 48px (32px font with Small text on) | 700 | SHIPPED |
| Full-page database title | 32 / 38.4px | 700 | SHIPPED |
| Inline database title | 22 / 33px | 700 | SHIPPED |
| Heading 1 | 30 / 39px | 600 | SHIPPED |
| Heading 2 | 24 / 31.2px | 600 | SHIPPED |
| Heading 3 | 20 / 26px | 600 | SHIPPED |
| Body text | 16 / 24px | 400 | SHIPPED |

Headings keep `text.primary` and the body family; size and weight do all the work. Page-title placeholder is `#37352f26` / `#373737` (`pageTitlePlaceholderTextColor`, SHIPPED).

**Letter spacing:** no token exists. The type scale never sets it. A few one-off uses ship: `0.5px` with uppercase on the small "OPEN" button (`26870-1bb968cfc726de32.js` module 931535), and `.04em` and `.06em` once each in [C]. SHIPPED. Section headings are sentence case (`textTransform: "initial"`).

---

## 3. Spacing, radius, elevation, motion

### 3.1 Spacing

No named spacing scale was found in the app bundle. Component code uses literals, almost all from **2, 4, 6, 8, 10, 12, 16**. INFERRED. Notion's developer kit for custom blocks does name tokens (`--spacing-12`, `--radius-12`, `--bg-base`, `--content-primary`, `--border-primary`), but the docs page gives no values except by name (FIRST-PARTY, [Appearance](https://developers.notion.com/custom-blocks/guides/appearance)).

### 3.2 Radius, border, icons

| Item | Value | Source | Tag |
|---|---|---|---|
| Tags, small buttons (16 to 20px), "OPEN" button | 4px | [B] 399411; tag 696654 | SHIPPED |
| Buttons, inputs, menu items, sidebar rows, tooltip | 6px | [B] 399411, 287562, 255069, 51831, [S] 521903 | SHIPPED |
| Extra-large button, toast | 8px | [B] 399411, 789188 | SHIPPED |
| Popover, callout | 10px | 182718, [P] 426791 | SHIPPED |
| Dialog | 12px | 171849 | SHIPPED |
| View tabs, filter pills | 20px and 32px (fully round at their heights) | [V], 729514 | SHIPPED |
| Checkbox | 3px | 382726 | SHIPPED |
| Border width | 1px everywhere, often drawn as `box-shadow: 0 0 0 1px` | [V], 287562 | SHIPPED |
| Icon sizes | xxs 12, xs 14, sm 16, default 20, lg 22, xl 32 | module 244996 | SHIPPED |
| Corner smoothing (desktop shell only) | `-electron-corner-smoothing: 61.8034%` on `*` | [C] | SHIPPED |

Corner smoothing is an Electron-only property. Tauri uses WebKit, so plain `border-radius` is the correct rendering (INFERRED).

### 3.3 Shadows

Source: [T]. The last or first layer is always the 1px ring. The dark ring is the solid `#383836`.

| Token | Light | Dark | Use | Tag |
|---|---|---|---|---|
| `shadow.outline.sm`<br>`--c-shaOutSm` | `0px 2px 4px 0px #0000000a, 0px 0px 0px 1px #2a1c0012` | `0px 0px 0px 1px #383836, 0px 2px 4px 0px #19191914` | Small raised items | SHIPPED |
| `shadow.outline.md`<br>`--c-shaOutMd` | `0px 8px 12px 0px #19191907, 0px 2px 6px 0px #19191907, 0px 0px 0px 1px #2a1c0012` | `0px 0px 0px 1px #383836, 0px 4px 12px -2px #19191914` | **Popover (light)**, side peek | SHIPPED |
| `shadow.outline.lg`<br>`--c-shaOutLg` | `0px 20px 24px 0px #1919190d, 0px 5px 8px 0px #19191907, 0px 0px 0px 1px #2a1c0012` | `0px 0px 0px 1px #383836, 0px 14px 28px -6px #19191933, 0px 2px 4px -1px #1919191e` | **Popover (dark)**, hover sidebar | SHIPPED |
| `shadow.outline.diffuse`<br>`--c-shaOutDif` | `0px 12px 32px 0px #19191907, 0px 0px 0px 1px #2a1c0012` | `0px 0px 0px 1px #383836, 0px 12px 32px 0px #19191966` | Soft float | SHIPPED |
| `shadow.outline.scrim`<br>`--c-shaOutScr` | `0px 24px 48px 0px #1919193d, 0px 4px 12px 0px #19191924, 0px 0px 0px 1px #2a1c0012` | `0px 0px 0px 1px #383836, 0px 24px 48px 0px #191919a3, 0px 4px 12px 0px #1919198f` | Dialog | SHIPPED |

### 3.4 Motion

| What | Duration and easing | Source | Tag |
|---|---|---|---|
| Button background | 20ms ease-in (base class); newer buttons `background .1s ease-in-out` | [B] 399411, 912946 | SHIPPED |
| Menu item background | 20ms ease-in | 255069 | SHIPPED |
| Sidebar row background and hover actions | 150ms ease | [S] | SHIPPED |
| Chevron rotation | 200ms ease-out (rows); 100ms ease-out (section headings) | [S]; 521903 | SHIPPED |
| Checkbox | background 200ms ease-out | 382726 | SHIPPED |
| Toggle | 200ms ease-out | 813415 | SHIPPED |
| Popover open | opacity 0 to 1, scale .96 to 1, 200ms ease | 182718, 654979 | SHIPPED |
| Dialog open | opacity 0 to 1, scale .97 to 1, 200ms ease | 171849 | SHIPPED |
| Tooltip | 50ms ease-out after a 150ms delay | 51831 | SHIPPED |
| Toast | 300ms, scale .96 to 1 | 789188 | SHIPPED |
| Reduced motion | Durations drop to 1ms | 654979 | SHIPPED |

Curves that also ship: `cubic-bezier(.45,0,.55,1)`, `cubic-bezier(.32,.72,0,1)`, `cubic-bezier(.2,.8,.2,1)`, `cubic-bezier(.33,1,.68,1)`. SHIPPED.

---

## 4. Components

### 4.1 Buttons

Sizes, all weight 500 and line height 1.2 [B module 399411]:

| Size | Height | Padding inline | Radius | Font | Icon gap | Tag |
|---|---|---|---|---|---|---|
| xxs | 16px | 4px | 4px | 12px | — | SHIPPED |
| xs | 20px | 6px | 4px | 12px | — | SHIPPED |
| sm | 24px | 6px | 6px | 14px | 6px | SHIPPED |
| **md (default)** | 28px | 8px | 6px | 14px | 6px | SHIPPED |
| lg | 32px | 12px | 6px | 14px | 8px | SHIPPED |
| xl | 36px | 12px | 8px | 14px | 8px | SHIPPED |

Pill shape: radius 9999, padding +2px. Icon-only: square, no padding. The quiet button uses weight 400 unless emphasised (module 406910).

| Variant | Rest | Hover | Pressed | Source | Tag |
|---|---|---|---|---|---|
| Primary (dialog) | fill `#2783de`, white text | `#0077d4` | `#006bc7` | 245464 | SHIPPED |
| Primary (general) | fill `#2783de` with the blue palette, text `#f3f9fd`; with no palette, fill `#2c2c2b` and text `#f0efed` | blue: `#1f76cc` / `#3d90e1` (computed) | blue: `#1c69b6` / `#539ce5` (computed) | [B] 912946 | SHIPPED; computed cells INFERRED |
| Outline = secondary | transparent, 1px `#1c13011c` / `#ffffeb1a`, `text.primary` | `#211b170d` / `#ffffff0e` | `#211b1714` / `#ffffff15` (computed) | [B] 808446 | SHIPPED; computed cells INFERRED |
| Outline (dialog) | fill `#ffffff` / `#252525`, 1px `#e6e5e3` / `#383836` | `#efefee` / `#2f2f2f` | `#dfdfde` / `#252525` | 245464 | SHIPPED |
| Tint | fill `#2a1c0012` / `#fffff315` | alpha x1.5 (computed) | alpha x2 (computed) | 374533 | SHIPPED; computed cells INFERRED |
| Plain = ghost | transparent, `text.primary` | `#211b170d` / `#ffffff0e` | `#211b171a` / `#ffffff1c` (computed) | 374533 | SHIPPED; computed cells INFERRED |
| Danger (dialog) | fill `#e56458`, white text | `#e8786e` (computed) | `#ec8d84` (computed) | 245464 | SHIPPED; computed cells INFERRED |
| Danger (menu item) | looks like any item | text and icon `#e56458` | — | 255069 | SHIPPED |

Cells marked "computed" are INFERRED. Dialog buttons are 32px high, 12px padding. **Disabled** is `opacity: .4`. **Focus** is `buttonBlueFocusRing` (section 1.5). SHIPPED.

### 4.2 Icon button

| Property | Value | Source | Tag |
|---|---|---|---|
| Size | 28px square (small: 24px), radius 6px | [P]; [B] 399411 | SHIPPED |
| Icon | 20px, `icon.secondary` `#8e8b86` / `#ada9a3` | 374533 | SHIPPED |
| Hover | `#211b170d` / `#ffffff0e` | 374533 | SHIPPED |
| Topbar | 28 x 28px, 20px icon | `desktopTopbar-bf5224d54abfbd1a.js` | SHIPPED |

### 4.3 Inputs, search, select

| Part | Value | Source | Tag |
|---|---|---|---|
| Text input | 14/20px, padding 4/10px, so 28px high; radius 6px; fill `#42230308` / `#fcfcfc08`; 1px ring `#1c13011c` / `#ffffeb1a` | `1559-e414235886eac19d.js` 287562 | SHIPPED |
| Other sizes | small 12/16px, large 15/26px, extra-large 17/32px | 287562 | SHIPPED |
| Search input | Same field with a leading icon (6px gap) and a trailing clear icon, 20px, tertiary | 287562 | SHIPPED |
| Placeholder | `text.tertiary` `#a19e99` / `#7d7a75` | date input | SHIPPED |
| Focus | `0px 0px 0px 1px #2383e2 inset, 0px 0px 0px 1px #2383e2` | [T], 287562 | SHIPPED |
| Error | `0px 0px 0px 1px #cd3c3a inset, 0px 0px 0px 1px #cd3c3a` | [T], 287562 | SHIPPED |
| Form field (large) | min-height 38px, radius 6px, 1px `border.strong` inset | form module | SHIPPED |
| Select | No native select. A button (28px) opens a menu; the current item has a check mark | 656252, 182718 | INFERRED |

### 4.4 Checkbox and toggle

| Part | Value | Source | Tag |
|---|---|---|---|
| Checkbox | 14px or 16px, radius 3px, 1px `#1b150030` / `#fffceb4e`, no fill | 382726, 394554 | SHIPPED |
| Checkbox hover | fill from `#42230308` / `#fcfcfc08`, adjusted by the state formula | 382726 | SHIPPED |
| Checked or mixed | fill `#2783de`, white mark 2px smaller than the box | 382726 | SHIPPED |
| Toggle track | 30 x 18px (compact 28 x 16), padding 2px, radius 44px | 813415 | SHIPPED |
| Toggle knob | 14px, white | 813415 | SHIPPED |
| Toggle off / on | `#8783784d` / `#7881874d`; on `#2783de` | 813415 | SHIPPED |
| Disabled | opacity .4 | 813415 | SHIPPED |

### 4.5 Tags

Source: module 696654; colours in section 1.6.

| Size | Height | Font | Padding inline | Radius | Tag |
|---|---|---|---|---|---|
| Extra small | 14px | 12px | — | 4px | SHIPPED |
| Small | 18px | 12px | 6px | 4px | SHIPPED |
| **Medium (default)** | 20px | 14px, line height 120% | 6px | 4px | SHIPPED |
| Large | 24px | 16px | 8px | 4px | SHIPPED |

- Gap between medium tags: 8px side by side, 6px between wrapped lines; small tags 6px and 4px (module 642065). SHIPPED.
- Status dot: 8px, 5px gap. SHIPPED.
- Removable token: a small x inside the tag; the pill form uses radius = height / 2. SHIPPED.
- Badge (module 746434): 11px / 500 / 1.3, padding 2/4px, radius 4px, `{c}.text.accentPrimary` on `{c}.background.secondaryTranslucent`. SHIPPED.

### 4.6 Tabs and segmented control

| Part | Value | Source | Tag |
|---|---|---|---|
| View tab, pills variant (what the database tab bar passes) | 32px high, padding 6/12px, radius 20px, 14px / 500 / 1.2 | [V] `notion-collection-view-tab` | SHIPPED |
| View tab, other variant | 32px high, 8px side padding, radius 6px, with a 2px `text.primary` underline when active | [V], [B] 399411 | SHIPPED |
| Unselected | no fill, `text.secondary` `#7d7a75` / `#ada9a3` | [V] | SHIPPED |
| Selected (pills) | fill `#211b170d` / `#ffffff0e`, `text.primary` | 406910, [V] | SHIPPED |
| Overflow | "N more…" button, padding 6/10px | [V] | SHIPPED |

**Segmented control:** no dedicated component was found in the files read. One leftover token fits, `buttonGroupBackground` `#ffffff` / `#2f2f2f` (SHIPPED value; its use is not verified). For All/Any, Notion's own filter editor uses an And/Or dropdown (not verified in code). The closest shipped pattern is the pill tab above.

### 4.7 Menu and popover

| Part | Value | Source | Tag |
|---|---|---|---|
| Popover | radius 10px, fill `#ffffff` / `#252525`, `shadow.outline.md` in light and `shadow.outline.lg` in dark | `14125-a12deca0bdfbce23.js` 182718 | SHIPPED |
| Item | min-height 28px, padding 0/8px, gap 8px, radius 6px, 14px / 120%, icon 20px | 255069, 95582 | SHIPPED |
| Item hover and keyboard focus | `#211b170d` / `#ffffff0e`, 20ms ease-in | 255069 | SHIPPED |
| Item caption | 12px `text.secondary` | 636518 | SHIPPED |
| Item disabled | content opacity .3 to .4 | 255069 | SHIPPED |
| Divider | 1px `border.primary` or `border.secondary` | 636518 | SHIPPED |

### 4.8 Tooltip, dialog, toast, callout, scrollbar

| Part | Value | Source | Tag |
|---|---|---|---|
| Tooltip | fill `#2c2c2b` and text `#f0efed` in both modes; 12px / 1.4; padding 5/8px; radius 6px; max-width 300px; gap 6px | 51831 | SHIPPED |
| Tooltip shadow | `0 4px 12px -2px #00000014, inset 0 0 0 1px #ffffff0d` | 51831 | SHIPPED |
| Dialog | radius 12px, fill `#ffffff` / `#202020`, `shadow.outline.scrim` | 171849 | SHIPPED |
| Dialog backdrop | `#0f0f0f99` / `#0f0f0fcc` | `17970-8109b8ed4225f104.js` 781036 | SHIPPED |
| Toast | dark in both modes: fill `#202020`, 1px `#2c2c2b`, text `#f0efed`; 280px wide, min-height 40px, padding 8/8/4/8px, radius 8px, 15px blur | `Toaster-508dbda03cddeed1.js` 789188 | SHIPPED |
| Error toast | fill `#fce9e7` / `#502c29`, border `#f7d9d5` / `#502c29` | 789188 | SHIPPED |
| Callout | padding 12px, radius 10px; coloured fill with no visible border, or no fill with 1px `#1c13011c` / `#ffffeb1a` | [P] 426791 | SHIPPED |
| Callout fill | `{c}.background.secondary`, except gray in light, which uses `gray.background.primary` `#f9f8f7` | [P] 419507 `ed` | SHIPPED |
| Scrollbar | `scrollbar-color: color-mix(in srgb, text.tertiary 50%, transparent) transparent`; `scrollbar-width: auto`. Set only when the system shows permanent scrollbars; overlay scrollbars are left alone | `87562-a85a447d1b248fd4.js` 39939 | SHIPPED |

**Page banners** exist in named styles (red, blue, beige, white, purple, yellow, light gray and others, [P] module 646478). Their padding and exact colours were not verified.

### 4.9 Sidebar row

| Part | Value | Source | Tag |
|---|---|---|---|
| Row | 30px high, padding 4/8px, radius 6px, 14px / 400 | [S] | SHIPPED |
| Rest | `text.accentPrimary` `#5f5e59` / `#bcbab6` | [S] | SHIPPED |
| Hover and selected | fill `#211b170d` / `#ffffff0e`, `text.primary`; background 150ms ease | [S] | SHIPPED |
| Icon | 20px page icon in a 22 x 18px box, 8px gap, colour `#91918e` / `#9b9b9b` | [S] | SHIPPED |
| Chevron | 12px, `icon.tertiary`; **replaces the page icon on hover**; rotates in 200ms | [S] | SHIPPED |
| Indent | +8px per level | [S] outliner | SHIPPED |
| Row actions | hidden at rest; fade in over 150ms on row hover, right-aligned | [S] | SHIPPED |
| Section heading | 12/16px, 500, sentence case, `text.tertiary`; row 30px high; turns `text.accentPrimary` on hover and shows a 12px chevron | `13074-d76d174afdf7345e.js` 521903 | SHIPPED |
| Section gap | 12px below each section, 1px between rows | 521903 | SHIPPED |
| Count | No page counts were found in the tree code. Unread badge only: 12px high, 9px / 600, round, `#e56458` | [S] | SHIPPED |

The 8px indent is small because the 22px icon slot carries most of the hierarchy. The library tree uses 24px per level instead.

### 4.10 Database table

| Part | Value | Source | Tag |
|---|---|---|---|
| Row height | 36px | module 47080 `wc`, [V] | SHIPPED |
| Header height | 36px (32px inside a timeline) | [V] `notion-table-view-header-row` | SHIPPED |
| Header text | 14px, no weight override seen, `text.secondary` `#7d7a75` / `#ada9a3`, with a property icon | [V], `69501-ca063b0bf2d0b871.js` 723652 | SHIPPED |
| Header padding | 8px inline | [V] | SHIPPED |
| Cell padding | 7.5/8px text, 8/8px default, 10/8px checkbox, 6/8px button | module 642065 | SHIPPED |
| Grid lines | 1px `#2a1c0012` / `#fffff315` under every row and between columns | [V] `notion-table-view-cell` | SHIPPED |
| Header lines | the same colour, inset top and bottom | [V] | SHIPPED |
| Row hover fill | **None found.** Hover reveals the checkbox and the "OPEN" button instead. `tableRowHoveredBackground` `#37352f06` / `#ffffff0e` is used only on add-row and load-more buttons | [V] | INFERRED |
| Synced read-only column tint | `rgba(55,53,47,.03)` / `rgba(255,255,255,.045)`, with `text.secondary`; set for externally synced (Jira) properties, not for hover | [V], 53614 | SHIPPED |
| Active cell | inset 2px `#2783de`, radius 2px, over `rgba(35,131,226,.07)` | [V] | SHIPPED |
| Selected row | `rgba(35,131,226,.14)` overlay in both modes, fading in; the shared selection halo, 2px inset. Rows pass a 6px radius (the block default is 4px) | [P] 365711; [V] `haloStyle`, 387340 | SHIPPED |
| Row open in peek | `rgba(35,131,226,.025)` with an inset 1.5px `#2783de` ring, radius 6px | [P] 387340 `wh` | SHIPPED |
| Checkbox column | sits 36px outside the left edge; fades in on hover, stays while selected | [V] `checkboxContainer` | SHIPPED |
| Muted row (fails the filter) | content opacity .5 | [V] | SHIPPED |
| Dragged row | opacity .4 | [V] | INFERRED |
| "OPEN" button on hover | 20px high, 12px / 500, uppercase, .5px spacing, radius 4px, `text.secondary` on `#ffffff` / `#252525` | `26870-1bb968cfc726de32.js` 931535 | SHIPPED |
| Add-row button | 28px high, radius 6px, padding 8px, `text.tertiary` | [V] | SHIPPED |
| Frozen column shadow | `linear-gradient(to right, #87837859, #87837833, #0000)` / `linear-gradient(to right, #78818759, #78818733, #0000)` | [T] | SHIPPED |

The selection fill is an overlay on top of the row, so it tints text and tags slightly. A plain row background in the same colour is a close match.

---

## 5. Layout and larger parts

### 5.1 Window regions

| Region | Value | Source | Tag |
|---|---|---|---|
| Sidebar | fill `#f9f8f7` / `#202020`; right edge is a 1px inset shadow in `border.secondary` `#f0efed` / `#2c2c2b`; 8px side padding | `mainApp` 293007 | SHIPPED |
| Sidebar width | 240px default store; one path raises anything under 270px to 270px | 984858, 293007 | SHIPPED |
| Collapsed sidebar on hover | floats: fill `#ffffff` / `#202020`, `shadow.outline.lg`, radius 8px | [S] | SHIPPED |
| Topbar | 44px high (52px variant), page background, padding 12px start and 10px end, 14px breadcrumb | `desktopTopbar`, 892061 | SHIPPED |
| Page | content column 708px; 126px side padding | module 475097 | SHIPPED |
| Database toolbar | exact order and spacing not verified | — | not verified |

Search is a magnifier icon that opens into a field; filter, sort and group live in the view's settings (FIRST-PARTY, [views, filters and sorts](https://www.notion.com/help/views-filters-and-sorts)).

### 5.2 Filter pills

| Part | Value | Source | Tag |
|---|---|---|---|
| Shape | 24px high, radius 32px, padding 0/8px, 14px, gap 6px, small chevron | module 729514 | SHIPPED |
| Inactive | transparent, `text.secondary`; hover `#211b170d` / `#ffffff0e` | 729514 | SHIPPED |
| Active | `#2783de` text on `#007cd718` / `#439bff3d` | 729514 | SHIPPED |

### 5.3 Side peek (closest match to our inspector)

| Part | Value | Source | Tag |
|---|---|---|---|
| Behaviour | "Open pages on the right side of the database. The rest of the database view continues to be interactive on the left." | [Help centre](https://www.notion.com/help/views-filters-and-sorts) | FIRST-PARTY |
| Width | smaller of half the window and 980px; minimum 564px | module 475097 | SHIPPED |
| Surface | `#ffffff` / `#202020`, `shadow.outline.md`, square corners | [K] 102736 | SHIPPED |
| Header | 44px high, 16px side padding, 8px gap | [K] 102736 | SHIPPED |
| Content padding | 76px each side | 475097 | SHIPPED |
| Property row | 34px high (24px small) | module 669137 | SHIPPED |
| Property label | 160px column (120 to 160px in page details), 14/20px (13/18px small), `text.secondary`, icon 6px before the text, 6px padding, radius 6px | `59293-16b6399821f8671d.js` 71712, 669137, 973037 | SHIPPED |
| Property value | 7/6px padding default, 6/6px text, 9/6px checkbox, 5/6px button; compact 5/6 and 4/6px | module 642065 | SHIPPED |

Our inspector is 290px, about half of Notion's 564px minimum. Borrow the row pattern, not the width: use the 24px small row with 13/18px text, and stack labels above long values.

### 5.4 How surfaces stack

| Layer | Light | Dark | Separated by | Tag |
|---|---|---|---|---|
| Page | `#ffffff` | `#191919` | — | SHIPPED |
| Sidebar | `#f9f8f7` | `#202020` | 1px edge | SHIPPED |
| Side peek, dialog | `#ffffff` | `#202020` | ring and shadow | SHIPPED |
| Popover, menu | `#ffffff` | `#252525` | ring and shadow | SHIPPED |
| Tooltip | `#2c2c2b` | `#2c2c2b` | contrast | SHIPPED |

In light mode everything above the page is white, so rings and shadows do the separating. In dark mode each layer gets lighter.

---

## 6. Contrast (WCAG)

Computed by script from the values above, with alpha composited first. All results are INFERRED. AA needs 4.5 for normal text and 3.0 for large text, icons and control edges. **Bold** is below 4.5.

| Text | Page L | Page D | Sidebar L | Sidebar D | Sidebar hover L | Sidebar hover D | Popover L | Popover D |
|---|---|---|---|---|---|---|---|---|
| `text.primary` | 13.98 | 15.30 | 13.18 | 14.18 | 11.96 | 12.15 | 13.98 | 13.34 |
| `text.secondary` | **4.27** | 7.52 | **4.03** | 6.97 | **3.66** | 5.97 | **4.27** | 6.56 |
| `text.tertiary` | **2.67** | **4.11** | **2.52** | **3.81** | **2.28** | **3.27** | **2.67** | **3.59** |
| `text.accentPrimary` | 6.50 | 9.07 | 6.13 | 8.41 | 5.56 | 7.21 | 6.50 | 7.91 |
| `blue.background.accentPrimary (accent)` | **3.90** | 4.51 | **3.67** | **4.18** | **3.33** | **3.58** | **3.90** | **3.93** |
| `blue.text.secondary` | **4.25** | **4.14** | **4.00** | **3.84** | **3.63** | **3.29** | **4.25** | **3.61** |
| `red.background.accentPrimary (danger)` | **3.34** | 5.27 | **3.14** | 4.88 | **2.85** | **4.19** | **3.34** | 4.60 |
| `red.text.secondary` | **4.27** | **4.12** | **4.02** | **3.82** | **3.65** | **3.27** | **4.27** | **3.59** |

| Pair | Light | Dark |
|---|---|---|
| White on primary button | **3.90** | **3.90** |
| White on primary button, hover | 4.58 | 4.58 |
| White on danger button | **3.34** | **3.34** |
| Active filter pill text | **3.45** | **3.07** |
| Focus ring `#2383e2` on page | **3.88** | 4.53 |
| Checkbox edge on page | **1.50** | **2.72** |
| Input edge on page | **1.26** | **1.34** |
| Tag: gray | 7.26 | 5.65 |
| Tag: brown | 7.00 | 6.14 |
| Tag: orange | 6.63 | 5.48 |
| Tag: yellow | 5.98 | 4.95 |
| Tag: green | 6.77 | 5.68 |
| Tag: blue | 6.89 | 5.83 |
| Tag: purple | 7.15 | 6.18 |
| Tag: pink | 7.15 | 6.18 |
| Tag: red | 7.19 | 5.51 |

**What this means for us**

- `text.secondary` and `text.tertiary` fall short of AA in light mode, and `text.tertiary` in dark too. Use tertiary only for decoration, or darken it.
- White on `#2783de` misses AA for 14px text. Using Notion's own pressed blue `#006bc7` as our resting fill gives 5.35. Same issue with the danger red.
- Tag text is comfortably readable in every colour.
- Checkbox and input edges are below 3.0, so the shapes rely on people recognising them.

---

## 7. What makes it look like Notion

1. **Warm neutrals, never pure grey text.** `text.primary` is `#2c2c2b`, sidebar `#f9f8f7`, borders `#e6e5e3`: red is always slightly above blue. Dark mode is the exception, with neutral surfaces (`#191919`, `#202020`) under warm text (`#f0efed`). [T]
2. **One quiet fill for most states.** Hover, keyboard focus in menus, and selected all use `background.interactiveTranslucent`, about 5% ink. Selected is marked by darker text, not by colour. [406910, 255069, S]
3. **Blue means action or on.** It appears on the primary button, checked boxes, active filters, focus and selection. The sidebar and tab styles read here do not use it. [245464, 382726, 729514]
4. **Colour belongs to the user's content.** Nine palette families exist for tags, text and callouts, while the interface around them stays grey. [T, 419507; names FIRST-PARTY]
5. **Tools appear when you need them.** Row checkboxes, "OPEN" buttons, sidebar actions and even the tree chevron are hidden until hover. [V, S]
6. **Compact, even rhythm.** 28px controls and menu items, 30px sidebar rows, 36px table rows, 44px topbar; 14px text and 6px radius throughout. [399411, 255069, 521903, 47080]
7. **Hairlines, not boxes.** Grid lines are 7% ink, and even popovers are outlined by a 1px ring inside the shadow. [V, T]
8. **Hierarchy from size and weight, not colour.** Headings use 600 and the title 700, all in the same text colour. Notion describes its page layout as built on "standardized spacings" that ensure "a feeling of rhythm" (FIRST-PARTY, [design blog, 18 March 2026](https://www.notion.com/blog/updating-the-design-of-notion-pages)). [649316]

---

## 8. What maps to ttrpg-shelf

Tokens are theme paths from section 1. The mapping itself is INFERRED: it is a design recommendation, not a Notion statement.

### 8.1 Our existing variables

| Ours (`src/app.css`) | Notion token | Light | Dark |
|---|---|---|---|
| `--bg` | `background.primary` | `#ffffff` | `#191919` |
| `--surface` | `background.elevated` | `#ffffff` | `#202020` |
| `--surface-2` | `background.secondary` | `#f9f8f7` | `#202020` |
| `--border` | `border.primary` | `#e6e5e3` | `#383836` |
| `--text` | `text.primary` | `#2c2c2b` | `#f0efed` |
| `--text-muted` | `text.secondary` | `#7d7a75` | `#ada9a3` |
| `--accent` | `blue.background.accentPrimary` | `#2783de` | `#2783de` |
| `--danger` | `red.background.accentPrimary` | `#e56458` | `#e56458` |
| `--accent-text` | always-white constant | `#ffffff` | `#ffffff` |
| `--canvas` | no equivalent; `background.tertiary` suggested | `#f0efed` | `#191919` (page) |
| `--radius` | 6px controls, 4px tags, 10px popovers, 12px dialogs | — | — |
| `--font-title` | no equivalent in the interface; Notion's titles use the sans stack | — | — |

One accent variable is not enough. Add separate variables for hover fill, pressed fill, selection fill, focus ring, tertiary text and popover surface.

### 8.2 Parts

| ttrpg-shelf part | Notion equivalent | Key values and tokens | Fit |
|---|---|---|---|
| Collection tree | Sidebar page tree (4.9) | 30px row, 6px radius, 14px; rest `text.accentPrimary`, hover and selected `background.interactiveTranslucent` | Strong |
| Tree counts | **Gap.** Notion shows none | 12px `text.tertiary`, right-aligned; swap for actions on hover | Ours to design |
| Tree hover tools | Row actions | 24px (small) icon buttons, 150ms fade | Strong |
| Sidebar headings | Section heading | 12/16px, 500, sentence case, `text.tertiary` (ours are uppercase 11px) | Strong |
| Tag filters | Filter pills (5.2) and tags (4.5) | Off: plain tag. On: `#2783de` on `blue.background.secondaryTranslucent` | Good; Notion filters from the toolbar, not a sidebar list |
| All/Any toggle | **Gap.** View tabs are nearest (4.6) | Selected `background.interactiveTranslucent` and `text.primary`; other `text.secondary` | Partial |
| Book table | Database table (4.10) | 36px rows, 8px inline padding, 1px `border.secondaryTranslucent` | Strong |
| Checkbox column | Hover-revealed checkbox | 14 or 16px box, 3px radius, checked `#2783de` | Strong |
| Selected row | Row selection halo | `rgba(35,131,226,.14)` in both modes | Strong |
| Hovered row | **Gap.** No fill found | `tableRowHoveredBackground` is the closest token | Ours to design |
| Book shown in the inspector | Row open in peek | `rgba(35,131,226,.025)`, inset 1.5px `#2783de` ring | Good |
| Missing file row | **Gap.** Filter-mismatch rows are nearest | Content at .5 opacity, plus a small red badge so opacity is not the only signal | Partial |
| Inspector panel | Side peek and property list (5.3) | `background.elevated`, 1px left edge, 24px small rows, labels `text.secondary` | Good; ours is much narrower |
| Removable chips | Multi-select tokens | 20px, 4px radius, 14px, palette fill, x inside | Strong |
| Search box | Search input (4.3) | 28px, `background.secondaryTranslucent`, 1px ring, blue focus | Strong |
| Sort select | Menu button and popover | 28px plain button; 10px-radius menu, 28px items | Good; Notion has no native select |
| Primary button | Primary (4.1) | Toolbars: 28px, `#2783de` with computed hover and pressed. Dialogs: 32px, `#2783de`, `#0077d4`, `#006bc7` | Strong |
| Default button | Outline | 1px `border.primaryTranslucent`, transparent | Strong |
| Danger button | Destructive | `#e56458`, white text; in menus, red on hover only | Strong |
| Dice roller panel | **Gap.** Popover surface is nearest | `popoverBackground`, 10px radius, `shadow.outline.md` / `.lg` | Partial: Notion's popovers close on outside click, ours stays open |
| Reader toolbar | Topbar (5.1) | 44px, page background, 28px icon buttons, 14px text | Partial: **no pager or zoom control was found** |
| Reader outline | Sidebar tree | Same row pattern, `background.secondary` | Good |
| Reader canvas | **Gap** | Light `background.tertiary`, dark `#191919` | Ours to design |
| Empty state | Empty database view | 14px `text.tertiary`, centred line and one action | Partial: exact layout not verified |
| Notices | Toast, or callout when inline | Toast: dark in both modes, 280px, 8px radius. Error: `red.background.secondary` | Good |
| Focus ring | Button ring | 2px gap then 2px `#2383e2` | Strong |

---

## 9. Not verified

- **Sidebar default width.** Code has both 240px and a raise to 270px, and which applies may depend on an experiment.
- **Row hover.** No hover fill was found in the table code. That is an absence in what was read, not proof.
- **All state colours made by formula** (pressed fills, danger hover). Computed here, not read from a browser.
- **Computed look of any component.** No logged-in screen was opened, so class overrides and experiments could change some values.
- **Not captured:** high contrast values, page-banner colours, empty-state layout, a segmented control, the And/Or control, exact database toolbar order.
- **Meaning of the variable prefixes.** `--c-` looks opaque, `--ca-` alpha in both modes, `--cl-` and `--cd-` alpha in light or dark only. INFERRED from values and the state formula.
- **Brand guidance.** `notion.com/brand` redirects into the app and searches of notion.com found no public brand guide, so none is cited.

---

## Appendix: module index

Which file holds each module number cited above. File hashes change with every Notion release.

| File | Modules |
|---|---|
| `13074-d76d174afdf7345e.js` | 521903 |
| `14125-a12deca0bdfbce23.js` | 51831, 182718 |
| `1559-e414235886eac19d.js` | 287562 |
| `17970-8109b8ed4225f104.js` | 171849, 781036 |
| `22037-6c624d8773aacfda.js` | 406910, 831177 |
| `26870-1bb968cfc726de32.js` | 931535 |
| `29343-95b23c49e45eb378.js` | 729514 |
| `34706-9f9a53675c2a1868.js` | 984858 |
| `35535-6f640dbd9f01d928.js` | 622858 |
| `35938-3cedf7708c3d4332.js` | 374533 |
| `59293-16b6399821f8671d.js` | 71712, 669137, 973037 |
| `68094-b729870e1e2ca1b5.js` | 244996 |
| `69501-ca063b0bf2d0b871.js` | 723652 |
| `72474-ced35a071c049c80.js` | 642065 |
| `86672-5d43e5615d82c960.js` | 245464 |
| `87562-a85a447d1b248fd4.js` | 39939 |
| `99676-78a4614e7cdd70d7.js` | 133251, 399411, 632079, 699422, 808446, 912946 |
| `14125-a12deca0bdfbce23.js` | 53614 |
| `ClientFramework-d4761f75049a15de.js` | 649316, 654979 |
| `CollectionViewBlock-266af0b4b7a222de.js` | 144492 |
| `Toaster-508dbda03cddeed1.js` | 789188 |
| `UISpacePermissionGroupToken-fc0a6dea9eed0ce1.js` | 365711, 387340, 47080, 95582, 255069, 382726, 394554, 419507, 426791, 636518, 646478, 656252, 696654, 746434, 813415 |
| `app-c12f46c4d36832aa.js` | 475097 |
| `desktopTopbar-bf5224d54abfbd1a.js` | 892061 |
| `mainApp-ffeded90dff90a4f.js` | 293007 |
| `peekRenderer-fb145ed89b317654.js` | 102736 |
